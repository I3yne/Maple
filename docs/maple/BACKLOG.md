# BACKLOG.md — deferred and found, each with its source

Items this round deliberately did **not** do. Sources: `ROUND0_PLAN.md` (cut
lists, §5 Deferred), `ROUND0B_PLAN.md` §5, `DECISIONS.md` (D-numbers),
`GOLDEN_COVERAGE.md` cuts, `CODEGEN_NOTES.md` gaps, `ROUND0_SPIKE.md`
findings. Round 1+ picks these up in roughly this order.

## Deferred by design (Round 1+)

| item | source | note |
|---|---|---|
| The compiler itself (parser/emitter) | ROUND0_PLAN §5, ROUND0B_PLAN §5 | Round 1's job; this round is contract + goldens only |
| Executing the rename (`MINT_*` → `MAPLE_*`, `.mint` → `.mple`) | ROUND0_PLAN §5; RENAME_PLAN D016 | plan is written; the deferred **collision check** of proposed names is still open (RENAME_PLAN §"deferred", R0-10) |
| Multi-world execution | ROUND0_INPUTS §5 (deferred); SPEC §11 | syntax kept free; Round 1 = default world only (`MAPLE0509`, D020); moving entities between worlds at runtime still open |
| Replication **code** (transport, `@replicated`/`@remote` emission) | ROUND0_PLAN §5; ROUND0B B4 | design only in `REPLICATION_DESIGN.md`; transport backend choice is needs-owner N7 |
| Editor tooling (Zed/VS Code beyond the import), docs site work, Roblox Studio checks | ROUND0_PLAN §5; ROUND0B_PLAN §5 | no Studio check needed for this round (plan §6) |
| `signal` keyword implementation | D024, needs-owner N9 | surface specified (SPEC §7.4); lands Round 1 by copying Mint's Signal module; owner decides timing |
| SignalPlus integration into the M4 runtime | Round 0 cut list (last item) | cut because `signal` landed in Round 1 scope instead; `vendor/signalplus` kept unused (I-06) until then |
| Observer merging (two `observe` statements with identical terms → one membership set) | CODEGEN_NOTES §"Observe statements" | Round 0 emits one runtime observer per statement; merging is an optimisation, not contract |
| Lifecycle runtime module (`runtime/lifecycle.luau`) | CODEGEN_NOTES, golden 18-hooks | golden pins module-local listener tables (D022); Round 1 may lift them into the runtime |
| Optional read/write conflict lint for same-phase handlers | O-05 (owner: no conflict check in Round 1) | ordering promise deliberately absent; a future lint goes here first |

## Found, not fixed (with reason)

| item | source | note |
|---|---|---|
| `luau-lsp analyze maple/` gate leg | Round 0 cut list | no clean baseline: 2 errors remain inside vendored `vendor/jecs` itself (spike Q13, `LuauSolverV2=true` still required); needs an accepted-suppression baseline or an upstream fix before the leg can be red/green |
| Windows timing flake `strict_luaurc::watch_brings_the_file_back_on_the_next_rebuild` | D017 (2 fails / 6 runs, recorded as-is) | B6 may fix cheaply (D017 addendum); otherwise stays recorded, accepted red: none |
| `on change` with an `old` value | D021 (rejected: taxes every `set`) | if the owner wants old values, the alternatives are a debug-only mode or a user-side cache — overrule D021 to reopen |
| Replication goldens (`emit to/except`, `net.allow`) | GOLDEN_COVERAGE cuts | no replication code this round; REPLICATION_DESIGN.md is the deliverable |
| `service` statement golden | GOLDEN_COVERAGE cuts | no headless behaviour to assert; the service seam is exercised by the fake-RunService goldens |
| feature 10's signals half (immediate-signal golden) | GOLDEN_COVERAGE cuts | blocked on D024/N9 (keyword not implemented yet) |
| Q15 `Rollback` side behaviour | D006 (docs silent; Studio showed connects both sides, never observed firing) | owner spot-check optional; `MAPLE0515` warning covers the caveat |
| Bind the **target** of a valued wildcard relation in the same loop as its value | D035 (SPEC §4.4 known limit) | one variable per term; `world:target` exists (C14) but no syntax exposes it yet — a `Targeting(_)`-style second binding or a target keyword would need a draft change |
| `world:target` performance in hot loops | D035 (unmeasured) | measure before recommending it in hot paths |
