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
   **Bindings (O-21/D035, SPEC §4.4):** every query term takes one positional
   slot; terms with no variable are padded with `_` when a later term binds
   (`for e, _, pos in world:query(Hostile, Position)`); optional terms are
   excluded from the query and read with `world:get` after the loop opens;
   a wildcard pair binds the slot value for a valued relation or a
   `world:target(e, Rel)` local for an unvalued one (pinned by
   `maple/codegen/query-bindings.test.luau`).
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
| 05-collection | tag → one entity + InstanceRef + same-name tag comp (D034); untag removes the comp (entity lives); destroy despawns (O-18) |
| 06-instance | `@linked` adopt-don't-recreate (O-07); destroying the Instance despawns the adopted entity (O-18/D034) |
| 07-fixed | fixed dt, catch-up cap, accumulator |
| 08-exclusivity | `jecs.Exclusive` replaces the holder's previous target |
| 09-side | client-only event builds on client, errors on server |
| 10-startup | startup phases run once, in order |
| 11-events | per-site cursor consumes each generation once |
| 12-signal | OnChange fires on set, not on in-place mutation (Q5/C25) |
| 13-registry | world/component/tag/resource registry, source-order ids (Q8), per-world resources (Q11) |
| 14-entity | anonymous+named creation, set/add/remove/get/has/despawn -> world:delete, default world (O-02) |
| 15-struct | struct templates compile away; O-01/D008 passing case (MAPLE0503 described) |
| 16-query-ops | all term kinds, `:cached()` (Q3), optional = separate read (Q4) |
| 17-rewrites | `hp -= 1` -> set (O-03), in-place table mutation, removal in own loop (Q12) |
| 18-hooks | add/remove hooks (C25), construct/destroy scope (D022), despawn -> world:delete |
| 19-observe | enter/leave with excluded terms (Q9 + B3c `excluded`), param binding |
| 20-q15-schedule | the eight usable Q15 events, one connection each (Q15a), home rotation (O-08) |
| 21-relations | pairs in bodies, valued relation, wildcard query (Q6) |

## Golden module shape (B3d, required by the line check)

Each `expected.luau` packs its prelude so that every emission lands on the
source's line: `--!strict` + one header line + requires + `Gen` + the build
opening + compressed setup must all fit ABOVE the first `on`/`observe` line of
the input; `sched:register(...function()` replaces `on <Phase>()` on its exact
line; bodies map line-for-line (`;`-joins where one source line expands to two
statements); blank expected lines are allowed only where the input line is
structure-only (`}`, `end`, blank, comment); verbose comments live AFTER
`return Gen` (generated region, past the source's line count — Mint's
`sourcemap.rs:95-100` pattern). Hook/observe emissions (`world:added`,
`Observer.new`) sit on their source lines too; phase opens are pinned by the
orderKey instead (`input.mple:<line>`).

## Observe statements and runtime observers

Two `observe` statements with identical terms compile to **two** runtime
observers in Round 0 (no merging — each `Observer.new` carries both callbacks,
the unused one a no-op). Merging them into one shared membership set is a
listed optimisation, not a pinned contract. Declared params (`e, hp`) are
bound by codegen via `world:get` (Q11 reads); the runtime passes only the
entity.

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
- **Mutation self-test:** `scripts/selftest-line-correspondence.sh` (proved in B3d):
  original passes; a blank inserted before a logic line fails ("blank/comment where
  input has logic"); a disjoint-identifier line swap fails ("no shared identifier").
- **Gate:** `maple/codegen/line-correspondence.test.luau` runs `checkLines` over every
  golden from `scripts/check-all.sh` (B3d).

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

## Round 1 addendum (M4–M8, D040–D045)

The emitter now runs end-to-end on the real compiler; these are the
additions beyond the Round-0 notes:

- **D040 line model in practice:** prelude groups pack top-down into the
  free lines above the first block; overflow `;`-joins onto the first
  block's open line; a project with **no blocks at all** emits the
  leftover groups as generated lines before the postlude (D045 fix —
  previously `Gen.build` never opened). `--!strict` never `;`-shares a
  line.
- **D041/D042 layout:** `maple build` writes `<out>/maple/{gen,registry,
  boot-*}.luau`, `<out>/maple/runtime/*`, `<out>/vendor/{jecs,signalplus}/*`
  plus `gen.luau.map.json`; every emitted `require` is derived from
  `EmitOptions.runtime_prefix` (`./runtime` from `maple/`), and the
  runtime's own two-level `../../vendor/...` requires resolve in both
  the repository and the output (same shape).
- **Bundle surfaces** the behavioural tests drive: `scheduler`, `events`,
  `binding`, `observers`, `signals`, `cursors` (per-site event readers),
  `lifecycle` (construct/destroy listener tables, D022).
- **`Gen.emit<E>` helpers** for declared events (inside `build`, before
  its `return`), `Gen.exclusiveTerm()`, `sched:setFixed(phase,
  opts.fixedStep or <dt>, opts.maxSteps or 4)` from the parsed
  `Phase { dt = … }` (SPEC §6.2).
- **`@collection("RobloxTag") tag MapleName`** binds the **Roblox** tag
  name to the Maple component (D045): `bindTag("RobloxTag", opts.MapleName)`.
- **`observe` with a statement body** spans its closure across the source
  lines (open line, body on its own lines, source `end` carries the
  close); comment-only bodies stay one line (golden 19 shape).
- **Signals (D044):** `local Signal = require("<runtime>/Signal")` at
  module scope, `local Name = Signal.new()` per declaration inside
  `build`, `signals = { Name = Name }` in the bundle; Mint's
  `Signal.luau` copied (O-19) with the require adapted to
  `../../vendor/signalplus/source`.
- **Q13 in `maple check`:** generated-code diagnostics are mapped back
  through the line model (lines never move; past-source lines use the
  map's `mapTo`), filtered to `gen.luau`.
