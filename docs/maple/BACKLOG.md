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
| ~~`signal` keyword implementation~~ | D024, needs-owner N9 | **done in Round 1 (D044)**: `maple/runtime/Signal.luau` copied from Mint, golden 22-signal |
| ~~SignalPlus integration into the M4 runtime~~ | Round 0 cut list | **done in Round 1 (D044)**: bundled by `runtime_assets` (7 files), byte-identical to upstream |
| Observer merging (two `observe` statements with identical terms → one membership set) | CODEGEN_NOTES §"Observe statements" | Round 0 emits one runtime observer per statement; merging is an optimisation, not contract |
| Lifecycle runtime module (`runtime/lifecycle.luau`) | CODEGEN_NOTES, golden 18-hooks | golden pins module-local listener tables (D022); Round 1 may lift them into the runtime |
| Optional read/write conflict lint for same-phase handlers | O-05 (owner: no conflict check in Round 1) | ordering promise deliberately absent; a future lint goes here first |
| `maple doctor` / `maple watch` | ROUND1 cut order; D043 | cut first in M6; `build`/`check`/`init`/`map` shipped instead |
| Roblox instance-require target for generated output | STUDIO_CHECK.md S6 | `gen.luau` requires modules by file path (lune shape); Studio needs instance requires or a Rojo transform — owner reports S6 first |
| Observer merging (identical terms → one membership set) | CODEGEN_NOTES §"Observe statements" | still one runtime observer per statement; optimisation, not contract |
| Lifecycle runtime module (`runtime/lifecycle.luau`) | CODEGEN_NOTES, golden 18-hooks | Round 1 kept D022's module-local listener tables (exposed via `bundle.lifecycle` for tests) |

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

## O-20 / N8: Mint lint classification (owed at M9)

Every lint in `docs/MINT/data/lints.json` (24 total), classified
for whether a future Maple round could use it as-is: **generic** (plain
Luau, any project), **OOP-specific** (needs Mint's class/object model —
Maple has no classes), **unknown** (a feature Maple has not adopted —
replication/remotes, deferred per `REPLICATION_DESIGN.md` / N7).
Round 1 implements only the `MAPLE05xx` set (SPEC §13), as O-20 says.

| code | name | Mint category | classification | note |
|---|---|---|---|---|
| `MINT0331` | narrowing-skipped | type | generic | Luau type narrowing; nothing Mint-specific. |
| `MINT0410` | uninitialized-field | type | OOP-specific | class fields of a Mint object. |
| `MINT0420` | yield-in-init | lifecycle | OOP-specific | constructors (`new`) of a Mint class. |
| `MINT0603` | lazy-registry-on-lune | compat | OOP-specific | Mint's lazy class registry on Lune. |
| `MINT0711` | yield-in-frame-handler | performance | generic | any per-frame handler (Maple's `on <Phase>` too). |
| `MINT1101` | remote-default-limit | network | unknown | remote rate/size defaults — replication (deferred). |
| `MINT1214` | possible-external-replicated-write | network | unknown | replicated-field writes — replication (deferred). |
| `MINT1215` | class-snapshot-chunk-ignored | network | OOP-specific | per-class replication snapshot chunks. |
| `MINT1216` | replicated-read-before-ready | type | OOP-specific | `System` fields of a class (Mint's ready model). |
| `MINT1608` | manual-package-in-wally-folder | project | generic | Wally folder hygiene; any Wally project. |
| `MINT2101` | double-destroy-pooled | memory | OOP-specific | pooled objects and their `Destroy`. |
| `MINT2102` | use-after-destroy | memory | OOP-specific | object fields after `Destroy`. |
| `MINT2103` | reentrant-changed | lifecycle | OOP-specific | reactive fields of an object. |
| `MINT2104` | replication-desync | network | unknown | replication desync — replication (deferred). |
| `MINT2105` | early-replicated-read | network | unknown | replicated System reads — replication (deferred). |
| `MINT2106` | replica-write | network | unknown | replica writes — replication (deferred). |
| `MINT2107` | unknown-replication-class | network | unknown | replication class ids — replication (deferred). |
| `MINT2108` | unknown-replication-op | network | unknown | replication opcodes — replication (deferred). |
| `MINT2109` | slow-startup-phase | lifecycle | generic | startup-phase timing; Maple has the same phases (SPEC §10). |
| `MINT2110` | slow-system-startup | lifecycle | OOP-specific | System dependency layers (Mint's Systems). |
| `MINT2111` | system-shutdown-timeout | lifecycle | OOP-specific | System shutdown (Mint's Systems). |
| `MINT2112` | bootstrap-root-missing | project | generic | bootstrap folder layout; any generated project. |
| `MINT2113` | remote-violation | network | unknown | remote violations — replication (deferred). |
| `MINT2114` | remote-never-arrived | network | unknown | remote connection — replication (deferred). |

Counts: **5 generic**, **10 OOP-specific**,
**9 unknown** (all replication). The generic five
(`MINT0331`, `MINT0711`, `MINT1608`, `MINT2109`, `MINT2112`) are the
candidates for a later Maple lint pass; the OOP-specific set dies with
the class model unless Maple grows one; the unknown set waits on the
replication decision.
