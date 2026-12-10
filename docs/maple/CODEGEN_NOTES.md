# CODEGEN_NOTES.md — what the Round 1 emitter must produce (M3 golden output)

**Status:** Round 0 does not run a compiler. Each `maple/golden/<nn>-<name>/` directory holds:

| file | role |
|---|---|
| `input.mple` | a small Maple source in the SPEC's syntax — the emitter's input evidence |
| `expected.luau` | **hand-written golden output** — the exact Luau shape the Round 1 emitter must match |
| `test.luau` | runs `expected.luau` against hand-made fixtures (fake RunService / CollectionService) and pins the behaviour |

All 12 tests run under Lune from the repo root gate (`scripts/check-all.sh` runs
`maple/**/*.test.luau`): **12/12 green** as of the M3 commit.

## Conventions the goldens pin (Round 1 must follow)

1. **Module shape.** Each scheduled source file emits a module exporting
   `Gen.build(world, runService, opts) -> { scheduler, ... }`. `opts` carries
   registry ids (`Health`, `Frozen`, …), the side, and test-visible sinks
   (`consumed`, `changes`). The bootstrap (SPEC §11) calls `build` per side.
2. **Registry order.** `sched:register(phase, orderKey, fn)` where `orderKey`
   is `"<source path>:<line>"`; inside a phase handlers are sorted by that key
   (D009) — the emitter must compute real line numbers from the source.
3. **One connection per event** (Mint scheduler shape, audit §3); the *home*
   schedule (first `on <Event>` block) installs `onTickEnd` buffer rotation
   (O-08).
4. **Query loops** compile to `world:query(...)` with `:without(T)` for `!T`
   terms (r4), in-place value updates (r3), and struct-field rebuilds for
   component structs (r12: `Health.set(e, { hp = hp.hp + 1 })`).
5. **Hooks:** `on change` → `world:changed(Comp, fn)` (run evidence, SPEC §7.1);
   `on add`/`on remove` → `world:added`/`world:removed`. **Several hooks per
   component are allowed** (O-14f, D-era spec §7.1): each compiles to its own
   listener on jecs' multi-listener signals (C25).
6. **Instances:** `@collection tag X` → `Binding:bindTag("X")` (lookup-or-create,
   D010/O-07); `@linked` → `Binding:adopt(inst, entity)` for pre-existing
   mappings. Never an id table (R0-08).
7. **Relations:** `relation R @exclusive` emits `world:add(R, jecs.Exclusive)`
   and pairs via `jecs.pair(R, target)` (r8).
8. **Startup:** `declareStartup` + `registerStartup` per file in
   `(path, line)` order; the bootstrap calls `runStartup()` once after requiring
   the phase file lists (r10).
9. **Sides:** `@client` gates client-only events; building the same shape for
   the server must fail at `declareEvent` (the runtime half of `MAPLE0502`, SPEC §13).
   09-side is the passing client case; the **diagnostic half** (rejection text on
   the server build) is asserted in `09-side/test.luau` — the compiler-side spelling
   is the `MAPLE0502` row of SPEC §13 and is a Round 1 acceptance item.

## Feature → evidence map

| dir | pins |
|---|---|
| 01-schedule | declared phase order, `(path,line)` order, emit → buffer → reader |
| 02-phases | per-event phase lists, runtime enable/disable |
| 03-queries | query loop decrements every entity each tick |
| 04-exclusions | `!Frozen` never visited (`:without`) |
| 05-collection | tag → one entity, InstanceRef stored, untag despawns |
| 06-instance | `@linked` adopt-don't-recreate (O-07) |
| 07-fixed | fixed dt, catch-up cap, accumulator |
| 08-exclusivity | `jecs.Exclusive` replaces the holder's previous target |
| 09-side | client-only event builds on client, errors on server |
| 10-startup | startup phases run once, in order |
| 11-events | per-site cursor consumes each generation once |
| 12-signal | OnChange fires on set, not on in-place mutation (Q9) |

## Startup file lists vs the M4 runtime (B3 note)

The draft's `PreStartup { file_stem, ... }` statements (SPEC §6.2, D028) are the
**compile-time** contract: the bootstrap requires those modules in listed order before the
phase runs. The M4 runtime keeps the simpler `declareStartup`/`registerStartup` API that
the `10-startup` golden exercises; the Round 1 bootstrap compiles the file lists down to
that API. Golden `10-startup`'s input is written with the draft statements.

## Line correspondence (O-12) — Mint's method, Maple's rule, the harness check

### What Mint guarantees (study evidence)

- **Mint's guarantee:** "generated Luau preserves source line numbers"
  (`docs/MINT/docs/LANGUAGE.md:45`) — declarations may span multiple lines "wherever Luau
  allows them" and still keep their numbers.
- **How (the edit model):** Mint does not re-print the file. It starts from the source text
  and applies compiler edits to it (`let mut out = source.to_owned()` —
  `crates/mint-core/src/codegen.rs:3611`), with a hard invariant: **every edit's replacement
  must contain the same number of newlines as the range it replaces** — otherwise `MINT0101
  "compiler edit changed source line count" / "report this compiler bug"`
  (`codegen.rs:3616-3631`). Same-line rewrites are chosen deliberately ("an insertion at
  `start` and `end` keeps every later line number intact" — `codegen.rs:3385-3386`), and
  multi-line rewrites zip result lines onto source lines 1:1 (`push_resolved`,
  `codegen.rs:71-90`).
- **Generated-only lines live at the end:** the source map handles output lines past the
  source's line count as `generated` entries starting at `line_count + 1`
  (`crates/mint-core/src/sourcemap.rs:95-100`) — hoisted/extra content is appended, never
  interleaved. Column edits on a matched line are recorded as column deltas
  (`sourcemap.rs:72-80`, `source_line == out_line`).
- **Known limits:** the guarantee is per-file (a class prologue can map whole generated
  lines to one source line via the map's `generated`/`lines` overrides,
  `sourcemap.rs:11-22`); the invariant is an internal "compiler bug" error, so a violation
  is caught by Mint's tests, not by users; documentation-wise only LANGUAGE.md:45 and the
  DECISIONS annotation note (`docs/MINT/docs/DECISIONS.md:232`) state it publicly.
- **How it's pinned:** the `MINT0101` invariant itself (a test can trip it), the sourcemap
  line-mapping path exercised by plugin goldens (DECISIONS.md:232 "line mapping … pass"),
  and `mint map` for the map format. (B1 study, file:line above.)

### Maple's rule (O-12)

1. Every **user-logic line** of the `.mple` source — handler/query/hook/observe bodies and
   the statements that open them — appears at the **same line number** in the emitted
   module, possibly rewritten (e.g. `hp -= 1` → `world:set(e, Health, hp - 1)`).
2. **Declarations are exempt** (may be hoisted to the registry file, merged or reformatted)
   — but exempt does not shift: a hoisted/replaced declaration line becomes a blank (or
   comment) pad at its original line number, so no later logic line moves.
3. **Expansions stay in their span:** an `entity { … }` (or any multi-statement expansion)
   emitted inside a function body occupies exactly the source construct's lines —
   one emitted statement per source line where possible, `;`-joined on one line when the
   source was one line, blank-padded when the expansion is shorter than the span.
4. Generated files that are not rewrites of a source file — the per-side **bootstrap** and
   the merged **registry** — are separate files; they carry no correspondence obligation.

### The harness check (`golden_harness.luau` → `Harness.checkLines`)

- Extracts **logic line numbers** from `input.mple`: body-opening lines (`on`, `for`,
  `observe`, their `end` lines) and every non-blank/non-comment line inside such bodies —
  skipping `--` comments. Declarations outside bodies are not logic lines (exempt).
- For each logic line `L`: `expected.luau` must have a **non-blank, non-comment** line at
  `L`, and that line must share at least one identifier token (length ≥ 2) with the input
  line (rewrite keeps identifiers: `hp -= 1` → `… hp - 1`). A shifted golden fails on the
  blank line; a swapped golden fails on the token overlap.
- **Limits (honest):** the check proves *position + anchor*, not full semantic equality —
  the golden `test.luau` pins behaviour, this pins lines. Token overlap can accept a wrong
  line that happens to share an identifier; that is acceptable for a *shift* detector and
  is mutation-tested.
- **Exemptions** (checked not at all): declaration lines outside bodies (registry hoisting
  pads them), `--!strict`/prologue lines, blank lines, comment lines, and the separate
  bootstrap/registry files (rule 4).
- **Mutation self-test:** `scripts/selftest-line-correspondence.sh` shifts a logic line in
  a copy of a golden's `expected.luau` and asserts `checkLines` fails (proved in B3d).

## Known gaps (honest list)

- Line numbers in `orderKey` are hard-coded to the current `input.mple` files;
  they are golden constants, not computed.
- `emit … to/except` audiences: the draft/O-14b model (audiences only on
  `@remote` events, Player-valued) has no golden — replication is design-only
  this round (REPLICATION_DESIGN.md).
- `MAPLE05xx` diagnostics have no executable tests (no compiler); the final
  numbering lives in SPEC §13 (renumbered in the B2 re-base).
- SignalPlus integration was cut (plan cut list, last item) — `12-signal` covers the
  jecs hook path, not Mint's SignalPlus runtime.
