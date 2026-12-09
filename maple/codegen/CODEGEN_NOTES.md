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
5. **Hooks:** `on change` → `world:changed(Comp, fn)` (run evidence, SPEC §9.1);
   `on add`/`on remove` → `world:added`/`world:removed`. One hook per
   component per event — a second is `MAPLE05xx duplicate hook`.
6. **Instances:** `@collection tag X` → `Binding:bindTag("X")` (lookup-or-create,
   D010/O-07); `@linked` → `Binding:adopt(inst, entity)` for pre-existing
   mappings. Never an id table (R0-08).
7. **Relations:** `relation R @exclusive` emits `world:add(R, jecs.Exclusive)`
   and pairs via `jecs.pair(R, target)` (r8).
8. **Startup:** `declareStartup` + `registerStartup` per file in
   `(path, line)` order; the bootstrap calls `runStartup()` once after requiring
   the phase file lists (r10).
9. **Sides:** `@client` gates client-only events; building the same shape for
   the server must fail at `declareEvent` (the runtime half of `MAPLE0502`).
   r9 is the passing client case; the **diagnostic half** (rejection text on
   the server build) is asserted in `r9/test.luau` — the compiler-side spelling
   is listed in SPEC §13's provisional table and is a Round 1 acceptance item.

## Feature → evidence map

| dir | pins |
|---|---|
| r1-schedule | declared phase order, `(path,line)` order, emit → buffer → reader |
| r2-phases | per-event phase lists, runtime enable/disable |
| r3-queries | query loop decrements every entity each tick |
| r4-exclusions | `!Frozen` never visited (`:without`) |
| r5-collection | tag → one entity, InstanceRef stored, untag despawns |
| r6-instance | `@linked` adopt-don't-recreate (O-07) |
| r7-fixed | fixed dt, catch-up cap, accumulator |
| r8-exclusivity | `jecs.Exclusive` replaces the holder's previous target |
| r9-side | client-only event builds on client, errors on server |
| r10-startup | startup phases run once, in order |
| r11-events | per-site cursor consumes each generation once |
| r12-signal | OnChange fires on set, not on in-place mutation (Q9) |

## Known gaps (honest list)

- Line numbers in `orderKey` are hard-coded to the current `input.mple` files;
  they are golden constants, not computed.
- `emit … to <audience>` audience filtering (SPEC §8) is only exercised with
  `to all`; `to server|client|query` has no golden yet (Round 1).
- `MAPLE05xx` diagnostics have no executable tests (no compiler); the codes live
  in SPEC §13 as provisional.
- SignalPlus integration was cut (plan cut list, last item) — `r12` covers the
  jecs hook path, not Mint's SignalPlus runtime.
