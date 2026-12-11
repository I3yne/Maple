# Maple progress

## Resume point (Round 1: the compiler)

- **Branch:** `round1-compiler` (from latest main `63f7909`, the merged PR #1).
  New PR opened early; not merged; `main` untouched. NOTE: this clone is
  **shallow** (history cut at the merge — Round 0 intermediate commits are not
  local; fetch/unshallow from GitHub if history is needed).
- **Plan:** `docs/maple/ROUND1_PLAN.md` (read); `ROUND0_INPUTS.md` §8+§9
  present (O-12..O-22, F-03, F-04); `AGENT_WORKFLOW.md` read. Rules: ROUND0_PLAN
  §4 except where ROUND1_PLAN §3 changes it; F-03 = trust only DECISIONS.md +
  SPEC.md (my Round 0b chat table was wrong).
- **Current milestone:** R1-M4 codegen (M0–M3 complete; commits `4bc9026`,
  `ba54ac2`, `30a12f1`, `70f3f27`, `55767ba`, `8ff2a23` on `round1-compiler`,
  PR #2; this checkout carries the round-1 history merged onto the Arena
  branch — work continues here, push only to `arena/d24c9428-maple`).
  - **M4 status (uncommitted):** line-model emitter (D040) —
    `parse_project`/`emit_project` in document coordinates,
    `maple_only_lines`, prelude packing (stops at real code; merges onto
    the first block open line when free lines run out; D040 demo = a file
    with no leading comments, test `codegen_build.rs`),
    `;`-join/spill rules, MAPLE0103 guard; registry module (golden13
    shape), per-side boots (D042), `runtime_assets.rs` (D041),
    `sourcemap.rs` (D040 map shape). `tests/codegen_goldens.rs` emits all
    21 goldens to `maple/codegen/real-output/` and runs
    `lune run line-correspondence-real.lua` (21× ok + mutation self-test
    ok). Semantic fixes from eyeballing real output: free-name scope
    chains (single-visit collect/scan), registry `opts.X` locals, `+` =
    optional in the parser (O-14a), `local x = @cached query`,
    atomic write fits, observe first-param signature + space joins,
    colon method rewrites (`world:set`, `despawn`→`delete`),
    entity-span clearing, hook head component split, exclusive relation
    `world:add(R, jecs.Exclusive)` (r7), loop vars registered for
    rewrites. `luau-lsp analyze`: 0 syntax errors across all 21 outputs.
  - **M5 ✓ (uncommitted):** `tests/codegen_behaviour.rs` compiles all 21
    goldens with the real compiler and runs their behavioural tests
    against that output — **21/21 PASS** (13 with a require-swap of the
    original `test.luau`, 8 with committed `test-real.luau` adaptations
    for expected-only instrumentation, see `docs/maple/GOLDEN_DIFF.md`).
    Codegen gaps found and fixed en route: implicit
    `declareEvent("Heartbeat", {phases})` for `on <Phase>` without a
    schedule, client-side default for client-only Q15 events, jecs require
    path derived from `runtime_prefix` (D041/D042 layouts),
    `sched:setFixed(phase, opts.fixedStep or <dt>, …)` from the parsed
    `Phase { dt = … }` (input 07 corrected to the SPEC §6.2 form — class
    G), `Gen.emit<E>` helpers, `Gen.exclusiveTerm()`, destroy listeners
    before `world:delete` (D022), bundle surfaces `cursors` +
    `lifecycle` (introspection for the adapted tests). Line check stays
    21/21 + mutation self-test ok; `luau-lsp analyze`: 0 syntax errors.
    GOLDEN_DIFF.md written (classes A–K, per-golden verdicts).
  - **M6 ✓ (uncommitted):** CLI commands `build` / `check` / `init` /
    `map` / `explain` (D043: doctor/watch cut per the plan's cut order).
    `build` writes the D042 layout (gen + map + registry + boots +
    runtime + vendor); `check` = one cross-chunk analyze pass +
    `luau-lsp analyze` on the emitted gen with O-12 line mapping (Q13),
    skipped with a note when luau-lsp is absent (CI has none);
    `init` scaffolds an `@schedule` + `on Update()` starter; `map`
    resolves a generated line (identity + rewritten flag / generated
    range `mapTo`). `analyze::split_chunks` is now pub (shared with the
    check pass). New tests/commands.rs (5) — maple-cli 12/12; D043 +
    ROUND_SUMMARY 43 fresh.
  - **M7 ✓ (uncommitted):** signals (N9/O-20, D044). `signal
    Name(params)` emits a module-scope Signal require + build-local
    `local Name = Signal.new()` + bundle `signals = { Name = Name }`;
    `:Fire`/`:Connect` pass through. Runtime = Mint's `Signal.luau`
    copied (O-19) with the require adapted to
    `../../vendor/signalplus/source`; `runtime_assets` bundles 7 files
    (Signal + SignalPlus bytes unchanged). Lune host shims for
    `script`/`task` prepended to behavioural tests (Mint round15
    getfenv pattern — vendored bytes stay pristine). New golden
    **22-signal** (input/expected/test) — line check + behavioural
    22/22 PASS; `maple check` severity parsing fixed (trim after `)`).
    D044 + ROUND_SUMMARY 44 fresh.
  - **M8 ✓ (uncommitted):** `examples/first-game/` — movers, hostile +
    health, `on add` hook, two observes, `event Damaged`, Heartbeat +
    PreRender schedule, `@collection` (plain + renamed `EnemyNPC`),
    `@linked Part`, `Startup` hook — check + build green through the
    real CLI (`maple check` 0 errors, `maple build` full D042 layout).
    `default.project.json` (Rojo) + `runner.client.luau` entry +
    `docs/maple/STUDIO_CHECK.md` (S1–S7, every Studio-only item marked
    "not verified here", report template). Three codegen fixes
    (D045): renamed `@collection` binds the Roblox tag name; observe
    statement bodies span their source lines (no duplicate out-of-
    closure code); decl-only projects still open `Gen.build`.
    Gate test `studio_example_builds` (maple-cli 13/13). out/ ignored.
  - **M9 ✓ (uncommitted):** docs/closeout — root `README.md` (what
    Maple is + how to build + CLI), `CODEGEN_NOTES.md` Round-1 addendum
    (D040–D045), `OWNER_CHECKS.md` R1-01…R1-05, `BACKLOG.md` Mint-lint
    classification (O-20/N8: 24 lints = 5 generic / 10 OOP-specific /
    9 unknown, all replication) + signal rows closed + new deferred
    rows (doctor/watch, instance-require target, observer merging),
    `THIRD_PARTY_NOTICES.md` SignalPlus now-used + Mint Signal copy,
    reading list extended (GOLDEN_DIFF, example + STUDIO_CHECK),
    ROUND_SUMMARY regenerated (45, --check OK).
  - **Round 1 complete pending final gate + push.**
  - ~~M0(a)~~ ✓ Mint-gate call removed from `scripts/check-all.sh` (it was
    already commented on main; the block + stale header are now gone),
    `scripts/check-mint.sh` added (opt-in), and the missing
    `maple/codegen/*.test.luau` gate section added (the O-12 sweep
    `line-correspondence.test.luau` was orphaned — header promised a glob the
    gate did not have; now runs, 21/21 ok).
  - **Gate measured: EXIT=0 in 3s** (`/tmp/gate.log`: 21 golden + 4 runtime +
    1 codegen + 2 selftests). Old gate time not re-measured (Mint gate
    removed; Round 0b runs were minutes).
  - Tools: fresh sandbox restored with `MINT_SANDBOX_OFFLINE=1
    MINT_ALLOW_TOOL_FALLBACK=auto bash setup-tools.sh` (SETUP_EXIT=0; lune
    0.10.5, luau-lsp 1.70.1, Rojo 7.7.0). `setup-zed-tools.sh` NOT needed
    anymore for the Maple gate (Mint gate out).
  - **M0(b) ✓** `scripts/gen-round-summary.sh` (python in sh, `--check` mode,
    `MAPLE_ROOT` override for the selftest) generates `ROUND_SUMMARY.md` from
    DECISIONS.md; every entry D001–D033 now carries `importance:` +
    `changes-syntax:` (rubric in the DECISIONS preamble). Gate section
    `round-summary freshness` + mutation self-test
    `scripts/selftest-round-summary.sh` (unknown id / wrong title / stale
    body all rejected; baseline passes). Gate: **EXIT=0, 3s**.
  - **F-03 demonstration (old wrong file vs generated):** the old hand-written
    summary said `D019 @schedule/@world attribute-only`, `D020 spawn()`,
    `D028 type/let/array[T] type system` and listed a fake id `D019a`; the
    generated file says `D019 Main.resource on an already-existing resource`,
    `D020 Round 1 meaning of in <World>`, `D028 Startup file-list entries are
    unique file stems` — matching DECISIONS.md exactly (gate-proven).
  - **M0(c) part 1 — O-18 ✓** SPEC §8.2 rewritten (same-name Maple tag from
    `@collection tag X`; untag removes the comp, entity survives; destroy
    despawns via `Instance.Destroying` + `IsDescendantOf` check; unparent
    changes nothing). Claims C27/C28 added (official docs fetched
    2026-12-09). Decision **D034** (red-first: 5 failures on old binding →
    12/12 green). `binding.luau` policy + harness fake instances gained
    `Destroying`/`IsDescendantOf`; goldens 05/06 rewritten (re-tag reuses the
    entity; destroy despawns); CODEGEN_NOTES/GOLDEN_COVERAGE rows updated.
    Gate **EXIT=0, 3s** (line-correspondence 21/21).
  - **M0(c) part 2 — O-21 ✓** run-verified (`maple/spike/r1_o21_bindings.luau`
    + `r1_o21_hooks_probe.luau`): positional slots with nils (C10), tags and
    given unvalued pairs yield nil (C6/C7), valued pairs yield their value
    wildcard AND given (C9/C13), `world:target` returns the target (C14),
    `add` idempotent vs `set` re-fires `changed`. Two corrections to O-21's
    proposal logged in **D035**: wildcard yields value-or-`world:target` (never
    the target from iteration); valued given-target pairs DO yield. SPEC §4.4
    written (binding table + `_` padding rule + valued-wildcard limit),
    claim C29, gate test `maple/codegen/query-bindings.test.luau` (PASS),
    `binding.luau` tags now use `world:add`, CODEGEN_NOTES padding note,
    BACKLOG rows. Gate **EXIT=0, 3s** (172 ok).
  - **M0(d) ✓** SPEC §15 now covers O-01..O-22 (rows O-18..O-22 added;
    precedence line updated to O-01..O-22).
  - **M0(e) ✓** golden 16 extended with `read`/`const`/`without`/`with`/`?`
    forms (two new loops, 4 new assertions) + SPEC §16 `PrefKw` rule
    (**D036**). Golden 16 PASS; gate **EXIT=0**.
- **R1-M0 COMPLETE (a–e).** Decisions this milestone: D034, D035, D036.
- **Current milestone:** R1-M1 compiler workspace.
  - **Offline spike ✓:** temp crate (serde + serde_json) built and ran from
    Mint's vendor tree (`docs/MINT/.cargo/vendor`, 52 crates incl.
    full_moon-3.0.0, serde-1.0.229): `cargo build --offline` EXIT=0, run
    printed `{"x":1}`.
  - **Workspace ✓:** root `Cargo.toml` (resolver 3, edition 2024, v0.1.0) +
    `crates/maple-core` (VERSION const) + `crates/maple-cli` (bin `maple`:
    `--version`/`-V`/`--help`/unknown-command exit 1) + `Cargo.lock`.
    `maple --version` → `maple 0.1.0` (real run).
  - **Gate ✓:** cargo section in `check-all.sh` (sources
    `docs/MINT/tools/env.sh` when cargo is missing; creates git-ignored root
    `.cargo/config.toml` → Mint's vendor when present) + mutation selftest
    `scripts/selftest-cargo-gate.sh` (broken workspace rejected, real
    workspace passes, SELFTEST PASS). Decision **D037** (incremental copy
    strategy — full-copy-at-M1 does not compile because `build/*` pulls
    `remove later` OOP files).
- **Current milestone:** R1-M2 front end.
  - **M2a ✓ foundation:** `maple-core` now carries Mint's keep-as-is modules
    (O-19 copies): `invariant.rs` (verbatim), `paths.rs`, `diagnostics.rs`,
    `lexer.rs` (full_moon-based, incremental spans, nesting guard), `render.rs`,
    `catalog.rs` + Maple `data/keywords.json` (declarations/body/annotations
    per SPEC §16) + seeded `data/errors.json` (**D038**: `MAPLE0004/0101/0102`
    syntax block + SPEC §13 `0501..0515`; `0511`/`0515` = probable).
    `cargo test -p maple-core` **48/48**; workspace builds.
  - **M2b ✓ parser:** `ast.rs` (spans on every node) + `parser.rs`
    (recursive descent over the copied lexer): file kinds (`@world` /
    `@schedule` / side marker), all declarations with attributes and their
    argument forms (`@remote(client -> server)`, `@collection("X")`,
    `@replicated(all, unreliable)`), statements (entity/emit/on/observe/
    enable + Luau local/function/if/while/repeat/for/return/assign),
    query + object bodies with the §1.3 comma rule, relation args with `_`,
    typed fields, audiences (`to`/`except`), Pratt expressions with Luau
    precedence and call sugar. Decision **D039** (contextual dispatch, `!`
    substitution in the lexer, schedule/startup list separation).
  - **M2 tests ✓:** 23/23 SPEC_DRAFT_v2 example blocks parse
    (`tests/fixtures/draft/` + manifest); 5 negatives cover the syntax
    diagnostics (`MAPLE0101`, `MAPLE0102` x4 incl. the §2.4 no-comma case
    and §16's no-operator query rule, `MAPLE0004`); **all 21 golden
    inputs parse** too (they are multi-file documents split on
    `-- ==== FILE:` markers). `cargo test --workspace`: 2 + 62 + 7 green;
    gate **EXIT=0**.
- **R1-M3 ✓ semantics:** `crates/maple-core/src/analyze.rs` implements
  every SPEC §13 row with source locations — two-pass (project context:
  worlds/phases/components/tags/structs/relations/`on change` hooks, then
  per-file walk): **0501** undeclared phase (startup builtins exempt),
  **0502** unusable/client-only event handlers, **0503** struct template
  presence (O-01 first-letter match, own-struct exemption), **0504**
  read-only/unknown-type writes (D035 binding alignment), **0505** misplaced
  side markers, **0506** phase redeclaration, **0507** unschedulable events,
  **0508** side marker on @world/@schedule, **0509** non-default world use
  (declared + `in` + world-qualified calls), **0510** in-place mutation with
  an `on change` hook (warn), **0511** other-entity mutation in a query loop
  (warn, state kept through nested blocks), **0512** `on change` arity
  `(e, new)`, **0513** duplicate startup stems, **0514** annotation targets,
  **0515** `Rollback` scheduled (warn). 21 analyze tests green (each code
  fires with the right line; clean project + builtin phases report nothing).
  `maple explain <code>` (maple-cli `explain.rs`, Mint's format incl.
  certainty/fix vs causes) + 4 CLI tests (exit 0/2, unknown code).
  **Golden analysis integration:** all 21 golden projects analyzed —
  exactly the documented known findings: 7× `MAPLE0501` (goldens have no
  @schedule file; their headers say "hand-written, not compiled" — M5's
  GOLDEN_DIFF decides: add schedule chunks or overrule) and 1× `MAPLE0515`
  warning (golden 20 schedules Rollback on purpose, O-08). Workspace tests
  3+4+83+7+1 green; gate **EXIT=0**.
- **Next step:** R1-M4 codegen — line correspondence (O-12) and source map
  from the analyzed tree; CODEGEN_NOTES contract.
- **Then:** M0(d) O-18..O-22 into SPEC §15; M0(e) golden 16 header /
  missing forms; then M1..M9 per plan.
- **Skipped so far:** none this round.
- **Workspace note (rule 11):** the stale Round 0b workspace copies were
  replaced by main's versions before branching: `ROUND0_INPUTS.md` (missing
  §9), `ROUND1_PLAN.md` (absent), `docs/MINT/Cargo.lock` (+24 lines on main),
  `scripts/check-all.sh` (owner had commented the Mint call). Nothing of the
  stale copies differed from main beyond these (staged tree verified equal to
  `origin/main` before checkout).

### Round 0b history (previous round, complete)

**Round 0b COMPLETE: B0 ✓ B1 ✓ B2 ✓ B3a–e ✓ B4 ✓ B5 ✓ B6 ✓ B7 ✓** (all
committed+pushed). Full gate **GATE EXIT=0** in `/tmp/gate.log` — run *without*
the nested `docs/MINT/.git` (D032 cause removal) and *without*
`prepare-mint-git.sh` (deleted). Fresh sandbox restores only
`setup-tools.sh` + `setup-zed-tools.sh`; the one network fetch (grammar rev
cache, cold `docs/MINT/tools/zed-mint.git`) happens inside `zed_check` itself.

### Round 0b closeout counts

- Spike questions answered: **17 of 17** (Q01–Q17; Q17 new this round).
- SPEC: re-based on the draft row by row (`SPEC_REBASE.md`, 18/18 rows
  resolved, D019–D028); draft untouched (`git diff` empty).
- Goldens: **21 of 21** PASS; 12 features covered (plan's 12 + 2 features
  added; 13–21 = 9 new goldens); all 12 original inputs rewritten to draft
  syntax; all 21 `expected.luau` line-aligned (`checkLines` 0 failures).
- Runtime tests: **6** (core 4 + observer + two-observer).
- Mutation selftests: **2** (`selftest-gate-fails.sh`,
  `selftest-line-correspondence.sh` — original passes, blank-shift fails,
  disjoint-swap fails).
- Mint files touched (I-11): **2** — `scripts/zed_check.py` (D032),
  `crates/mint-cli/tests/strict_luaurc.rs` (D033).
- Decisions recorded: **D018–D033** (D015 marked superseded by D032).
- Interfaces/exits changed: **none** (no release; no Roblox run here).
- Owner checks: `OWNER_CHECKS.md` R0-01…R0-10 + R0b-01…R0b-05.
- Round summary + reading list: **`docs/maple/ROUND_SUMMARY.md`**.
- B2: `SPEC.md` rewritten on draft v2 (D018–D028); SPEC_REBASE rows resolved; `git diff SPEC_DRAFT_v2.md` empty.
- B3: (a) `GOLDEN_COVERAGE.md`; (b) 12 inputs → draft syntax; (c) goldens 13–21 added (21/21 green); (d) `Harness.checkLines` (O-12) on all 21 + `maple/codegen/line-correspondence.test.luau` in the gate + `scripts/selftest-line-correspondence.sh` (blank-shift + disjoint-swap mutations proved failing); (e) `CODEGEN_NOTES.md` → `docs/maple/CODEGEN_NOTES.md`. Observer: `excluded` option + Q17 stale-has fix (T7). M4 runtime 4/4.
- Head before this step: `0b72150`.

**Next actions:** B5 (THIRD_PARTY_NOTICES, BACKLOG, OWNER_CHECKS + M5 rename-count reconciliation per O-13) → B6 (Mint nested-git: prefer removing the cause, I-11) → B4 (REPLICATION_DESIGN per O-15) → B7 (`ROUND_SUMMARY.md` + closeout report; no offer-to-continue).
## Round 0 status table

| milestone | deliverable | status |
|---|---|---|
| M0 spike | `maple/spike/` q01–q15 + `ROUND0_SPIKE.md` (A1–A7, B1–B3, C Q1–Q15, D); `DECISIONS.md` D001–D016 | DONE |
| M0 A6 gate | root `scripts/check-all.sh`; Mint gate reached `zed_check` (19/20 → D015 nested-repo fix → zed green); full green run: see Closeout | DONE (see Closeout for the final EXIT) |
| M1 audit | `docs/maple/MINT_AUDIT.md` (16 dirs, 88 src files, 82 scripts, 15 runtime modules, 10 stages, 30 fixture dirs, cut list) | DONE |
| M2 spec | `docs/maple/SPEC.md` (O-01..O-11 mapped, EBNF, claims C1–C24, diagnostics MAPLE05xx, needs-owner N1–N6); draft absent — provenance noted | DONE |
| M3 golden | `maple/golden/01..12/` (input.mple + expected.luau + test.luau), `maple/codegen/golden_harness.luau` + `docs/maple/CODEGEN_NOTES.md` (B3e) — 12/12 green under Lune | DONE |
| M4 runtime | `maple/runtime/{scheduler,events,observer,binding}.luau` + red-first tests, 4/4 green; SignalPlus integration CUT (last cut-list item, noted in CODEGEN_NOTES) | DONE |
| M5 rename | `docs/maple/RENAME_PLAN.md` (rules, inventory with counts, pinned-name tests, order) + D016; no rename executed (read-only) | DONE |
| M6 housekeeping | this file, selftest, closeout | IN PROGRESS |

## Owner verification

All owner checks live in **`docs/maple/OWNER_CHECKS.md`** (moved in B5): IDs
R0-01..R0-10 (Round 0) and R0b-01..R0b-05 (this round). R0-03 is superseded by
R0b-02 (the spec was re-based on the draft).

## CI record

- Baseline `main` (import): Rust ubuntu/windows ✅, Catalog ✅, Docs site ✅ (run 48403246880 pre-existing failures diagnosed: Zed = squashed-history grammar rev → D007; Maple gate = missing tools → D015/CI steps).
- Per-job results for the final Round 0 run: filled in the Closeout after the last push.

## Closeout

_Final report uses AGENT_WORKFLOW §7 template. Gate: `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo EXIT=$?` → **EXIT=0** (log `/tmp/gate.log`, 3,977 lines, 0 `FAIL` lines; includes the unchanged Mint gate with `zed_check` 19 passed/1 skipped, all 12 golden tests, all 4 runtime tests, and `scripts/selftest-gate-fails.sh`). Head at writing: `6a95b99` (final CI result appended below after the last push)._

### 1. Status table per milestone

| milestone | commit(s) | decisions | proof |
|---|---|---|---|
| M0 spike | `2e9437c`+ … `099f38c` | D001–D007 | `docs/maple/ROUND0_SPIKE.md` A1–A7, B1–B3, C(Q1–Q15), D; every spike script exit 0 under `docs/MINT/tools/lune` |
| M0 A6 gate | `099f38c`, `812bcbd` | D007, D015 | `/tmp/gate.log` **EXIT=0** (root cause of the first red: `zed_check` needs a git repo at `docs/MINT` → D015 nested repo via `scripts/prepare-mint-git.sh`) |
| M1 audit | `ba6d6f3` | — | `docs/maple/MINT_AUDIT.md`: 16 dirs, 88/88 src files, 82 scripts, 15 runtime modules, 10 stages, 30 fixture dirs, cut list |
| M2 spec | `44a9b23` | D008–D014 | `docs/maple/SPEC.md`: O-01..O-11 mapped, EBNF, C1–C24 claims with spike tags, MAPLE0501–0511, N1–N6 |
| M3 golden | `524c4db`, `06bb8a6` | — | `maple/golden/01..12/` 12/12 PASS in the gate (log lines 3867–3922); `maple/codegen/CODEGEN_NOTES.md` |
| M4 runtime | `18a46b1`, `6a95b99` | D004 evidence | `maple/runtime/{scheduler,events,observer,binding}.luau` red-first, 4/4 PASS in gate (lines 3925–3960); `docs/maple/REPLICATION_DESIGN.md` |
| M5 rename | `0674df8` | D016 | `docs/maple/RENAME_PLAN.md`: 1,657 files, 182 `.mint`, 4,986 `.mint` occurrences, `MINT####` codes, env vars, order; no rename executed |
| M6 housekeeping | `6a95b99`, `8f1bf5e`, `3520c0a`, this commit | D017 | selftest `scripts/selftest-gate-fails.sh` (OK); closeout sections 1–8; status/owner tables |

### 2. Root cause per owner-reported problem

No owner-reported problems yet (first run of the round). Self-found and fixed:
`zed_check.fetch/rev` red on the import layout → D015 nested repo (test: gate zed leg green); golden dir location drifted from plan → moved to `maple/golden/<nn>-<name>/` (`06bb8a6`); SPEC hook line contradicted run evidence → corrected (`524c4db`).

### 3. What changed (counts)

Code: 4 runtime modules + 12 golden triples + harness + 3 scripts (`check-all.sh`, `prepare-mint-git.sh`, `selftest-gate-fails.sh`) + CI workflow. Docs: 9 files in `docs/maple/` (PROGRESS, SPIKE, DECISIONS D001–D016, MINT_AUDIT, SPEC, RENAME_PLAN, REPLICATION_DESIGN, this closeout). Checks: 16 Lune test files in the gate + 1 mutation selftest; Mint's gate unchanged (0 lines edited under `docs/MINT/`).

### 4. Exit codes / public interfaces changed

Gate script interface: none for the owner (`bash scripts/check-all.sh` as before); it now also runs the Maple legs. No program exit codes (no program).

### 5. Not verified here / skipped / cut

- **Not verified (owner, real tools):** Roblox Studio behaviour (side checks, RunService firing, real CollectionService), Zed editor load, VS Code extension, docs site in a browser, `luau-lsp` on the owner's machine. R0-01..R0-10 above.
- **Skipped with reason:** `luau-lsp analyze maple/` as a gate leg — spike Q13 shows 2 known errors inside `vendor/jecs` under SolverV2 (0 in consumers); no clean baseline exists yet (Round 1 item). Environment: release-asset hosts, crates.io, rust-lang.org, log-download host blocked (D007-era; recorded in DECISIONS).
- **Cut (plan §6 order):** only **M4 SignalPlus integration** — last in the cut order; reason: golden `12-signal` already pins the jecs hook semantics that matter (OnChange/on-set, in-place no-fire), and vendoring SignalPlus adds a second signal system without a consuming feature. Everything else (M5, all 12 golden features, instance binding, observer, REPLICATION_DESIGN) was kept.

### 6. Real CI state of the final commit

**Last CI-verified head: `8e67bbb` — run 48439513461 — conclusion success, 6/6 jobs:**

| job | conclusion |
|---|---|
| Rust (ubuntu-latest) | success |
| Rust (windows-latest) | success |
| Maple gate | success |
| Zed extension | success |
| Docs site | success |
| Catalog and extension | success |

History on this PR (all `gh run view`, per job): run 48424311710 (`3520c0a`) 6/6 success; run 48418525468 (`8f1bf5e`) 5/6 — `Rust (windows-latest)` failed Mint's `strict_luaurc::watch_brings_the_file_back_on_the_next_rebuild` timing test (flake, D017); run 48429743423 (`bb6789c`) 6/6 success; run 48435625849 (`be01614`) 5/6 — same windows flake (D017 addendum); run 48439513461 (`8e67bbb`) 6/6 success. Accepted red jobs: none — every red was the D017 flake and every affected head has a green run. This record's own commit is docs-only; its run is reported with the PR head.

### 7. Owner checks to run next

R0-01..R0-10 (section above), in order; R0-01 is the gate with EXIT=0.

### 8. Questions for the owner

1. RENAME_PLAN provisional names (`maple-core`, `.maple.toml`, `MAPLE####`) — confirm or override (D016).
2. SPEC §13 provisional diagnostics + `[designed here]` constructs — accept or amend (R0-03).
3. `net.allow` default-fail-closed toward the server (REPLICATION_DESIGN §4) — confirm.
