# Maple progress

## Resume point (Round 2: finish the compiler and add the LSP)

- **Branch:** `claude-main` (Round 2 work branch).
- **Plan:** `docs/maple/ROUND2_PLAN.md`.
- **Current milestone:** R2-M1 Completeness audit and closing gaps.
  - **Environment:** Linux Labe-Cachy 7.3.7-2-cachyos, 3.8Gi RAM. Limiting parallel jobs to 2 (`cargo build -j2`). Network/GitHub active.
  - **R2-M0 DONE:** gate EXIT=0, draft PR open (or CI runs on push), PROGRESS updated, pushed.
  - **R2-M1 DONE:** `docs/maple/COMPLETENESS.md` written (all SPEC constructs + MAPLE#### diagnostics audited with P/A/C/B/L verdicts, gaps listed, deferred items marked O-28).
- **R2-M2 DONE:** CLI complete — `maple watch` implemented (adapted from Mint's watch.rs), `maple_core::config` module added with `Config::load/parse` and `maple.config` default file. Gate EXIT=0.

  - **D046** tool lookup `MAPLE_LUNE` -> PATH -> `docs/MINT/tools/lune`
    -> `tools/lune`; missing = loud SKIP unless `MAPLE_REQUIRE_TOOLS=1`
    (the gate exports it). `crates/maple-core/tests/common/mod.rs` used
    by `codegen_goldens.rs` + `codegen_behaviour.rs` (hardcoded path
    gone); `tests/tool_lookup.rs`; `selftest-gate-wiring.sh`;
    `selftest-line-correspondence.sh` env.sh now guarded.
  - **D047** gate: `cargo build/test --locked`; `scripts/check-versions.sh`
    (pins read from `docs/MINT/scripts/setup-tools.sh`; below-pin +
    setup-tools fallback marker = WARNING, else FAIL); tracked-only
    post-gate `scripts/check-clean-tree.sh`; `selftest-versions.sh` +
    `selftest-clean-tree.sh`; `selftest-cargo-gate.sh` mirrors `--locked`.
  - **Report infra:** `docs/maple/REPORT_FORMAT.md`, `scripts/owner-report.sh`
    (writes `/tmp/owner_report.txt`), I-13 appended to ROUND0_INPUTS §10;
    DECISIONS D046+D047 (medium); ROUND_SUMMARY regenerated (47).
  - **Sandbox toolchain (restricted egress):**
    `MINT_SANDBOX_OFFLINE=1 bash docs/MINT/scripts/setup-tools.sh` gave
    cargo/rustc 1.97.0 + lune 0.10.5 + rojo 7.7.0 (all marked fallbacks,
    setup-tools markers present) and luau-lsp 1.70.1 (built). Maple's
    committed lock needs 3 crates Mint's bootstrap prunes ->
    `scripts/vendor-maple-offline.py` (vendored borsh 1.9.0, bytes
    1.12.2, cfg_aliases 0.2.2 + registry weak-feature lines; asserts
    `cargo generate-lockfile --offline` == committed lock, byte-for-byte).
  - **Gate ran once (pre-commit):** all sections green (goldens, runtime,
    codegen line-correspondence on real output, cargo test 122 passed,
    round-summary 47 fresh, all 11 selftests PASS); EXIT=1 only from the
    new clean-tree check seeing these uncommitted fixes (correct
    behaviour). Wall ~17 s (warm `/tmp/mint-target`).
- **R1b-M0 DONE (branch + CI hygiene, O-24):** gate fixes committed
  (`eb56fd3`, `eaaad73`), full gate **EXIT=0** at `eaaad73` (log:
  `docs/maple/reports/ROUND1B_gate_eaaad73.log`, 122 tests / 0 failing,
  9 s warm), pushed to `arena/d24c9428-maple` (`c5c67db` incl. the log)
  and fast-forwarded to `round1-compiler` (`8ff2a23..c5c67db`, PR #2
  follows the real head). **Real CI at `c5c67db` — 6/6 pass:** Maple
  gate 50s, Rust ubuntu 13m24s, Rust windows 9m8s, Catalog and
  extension 10s, Docs site 11m23s, Zed extension 1m53s
  (run 48791788988). The Rust jobs are green with no Lune installed —
  D046 skip policy proven in CI.
- **R1b-M1 DONE (O-23 Roblox target):** full gate **EXIT=0** at
  `a25e2d1` (log `docs/maple/reports/ROUND1B_gate_a25e2d1.log`: 128
  tests / 0 failing, 11 selftests PASS, line-correspondence **44
  goldens** = 22 Lune + 22 Roblox, clean tree, wall 9.5 s warm);
  log committed `dff9181`, pushed to both branches (ff verified),
  PR #2 head follows. (CI at `64cc10f` was 6/6 — run 48794352679;
  CI at `dff9181` = run 48804191105, in_progress at M2 time.)
  - **D048** `maple build` default = **roblox**: `EmitOptions.target`
    (struct `Default` stays Lune), `rojo`/`out_dir`/`errors`,
    `opts.require()` instance chains via new `crates/maple-core/src/rojo.rs`
    (Mint port, 4 unit tests); Rojo discovery `<input>/default.project.json`
    or `--rojo`; abort-before-write on unmapped pairs; `--target lune`
    byte-identical to the old output; `maple init` scaffolds the project
    file (Vendor = SIBLING of Maple under ReplicatedStorage); default `-o`
    = `<input dir>/out` (D042).
  - **D049** Roblox target rewrites the copied runtime/vendor file-path
    requires at build time (`rewrite_output_requires`); repo sources stay
    Lune-shaped (D041 unchanged).
  - **D050** boot opts = side + `collectionService = game:GetService(...)`
    + every `Registry.register()` export merged in (fixes S6-masked nil
    CollectionService and `bindTag` O-18 crashes; goldens unaffected).
  - **D051** rojo lookup in tests: `MAPLE_ROJO` -> PATH ->
    `docs/MINT/tools/rojo`, D046 skip/fail policy.
  - **Evidence (plan M1 a/b/c):** (a) `maple/codegen/roblox-harness.lua`
    + `crates/maple-cli/tests/roblox_target.rs::roblox_target_boots_in_fake_datamodel`
    — hermetic Rojo project, no-file-path walk, Lune boot: instance
    requires load `boot-client`, startup observers print `hostile
    entered`, `on add` emits `Damaged`, one Heartbeat tick via fake
    RunService (11 checks, exit 0); (b)
    `example_rojo_project_builds_with_rojo` — default-discovery build +
    `rojo build` of the committed example project (7.7.0, PASS);
    (c) roblox output has zero `require(".` — asserted in both tests.
    Goldens: second emission pass writes `real-output-roblox/maple/`
    (gitignored) and `line-correspondence-real.lua` checks it —
    **LINE-CORRESPONDENCE-REAL PASS (44 goldens)** = 22 Lune + 22 Roblox.
  - **Workspace tests after M1:** 128 passed / 0 failing (was 122).
  - DECISIONS D048–D051 (51 total); ROUND_SUMMARY regenerated + `--check` OK.
- **R1b-M2 DONE (example + Studio steps):** `runner.client.luau` now
  calls `boot.scheduler:runStartup()` after the boot print (the
  bootstrap step; without it the Studio session would never seed the
  arena); `docs/maple/STUDIO_CHECK.md` rewritten — S6 (file-path
  require blocker) removed as fixed by D048/D049, steps renumbered to
  S1–S6, a "verified without Studio (M1, gate)" column added to the
  facts table, expected S5 output matches the runner. Rebuild evidence:
  default-target build + `rojo build` + harness re-run all green.
- **R1b-M3 DONE (typecheck gate):** `luau-lsp analyze
  --flag:LuauSolverV2=true --definitions …/globalTypes.d.luau` over the
  real output of every golden (Lune), the Roblox golden output, and the
  built example (Roblox + rojo sourcemaps). Result: **0 type errors in
  generated/runtime code**; 15 allowlisted keys (11 generated
  `LocalUnused` + 4 vendor). Eleven fix groups (24 colon methods,
  literal-init constructors, hoisted `table.insert` args, comparator
  annotations, connect() hoist, `::`-cast nils, `Reader` self-type,
  annotated lifecycle listener tables, registry `:: any` result, dead
  jecs imports removed, roblox.project.json `$className`) — all
  classified in `docs/maple/TYPECHECK.md`. Gate leg:
  `scripts/selftest-typecheck.sh` (key-set equality vs
  `docs/maple/typecheck-allowlist.txt`, mutation-proven; D052).
  **Environment note:** the sandbox was re-cloned mid-milestone; recovery
  = fetch+reset to `26a3554`, restore the 5 M3 files from `/tmp/m3-backup`,
  re-run setup-tools.sh, then `scripts/vendor-maple-offline.py` (it
  vendors borsh/bytes/cfg_aliases — without it `--locked` fails and
  non-locked cargo prunes Cargo.lock; always `--locked`).
  `cargo test --workspace --locked` 128/0.
- **R1b-M4 DONE (generated reading list):** ROUND_SUMMARY reading-list
  item 6 is now derived from DECISIONS data (`importance: high` OR
  `changes-syntax: yes`, ascending) by `gen-round-summary.sh` — the old
  hand list was stale (missed D048–D052); 21 ids now, D053, `--check`
  still gates it (selftest-round-summary PASS).
- **R1b-M5 IN PROGRESS (closeout):** OWNER_CHECKS R1-02 replaced by the
  shorter M2 list (S1–S6, build gate-verified); final gate + report
  pending. **Next:** final gate at final head (record wall time), write
  `docs/maple/reports/ROUND1B_REPORT.md` per REPORT_FORMAT (<=60 lines,
  no offer to continue), push both branches, report real CI per job of
  the final head (O-24).
  closeout + `ROUND1B_REPORT.md` (REPORT_FORMAT, <= 60 lines, no offer
  to continue). Push every milestone to both branches; CI per job of
  the final head (O-24).
- **Owner may type "continue" at any point; resume from this block.**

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
