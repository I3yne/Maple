# Maple progress

## Resume point (updated after every sub-step)

_Where to continue. Update this after every sub-step. Never ask the owner; the owner's `continue` resumes here._

**Round 0b started** (fix-up of Round 0, same branch `round0-foundation`, same PR #1). Branch head at start: `a974be6` (`a974be6` = Round 0 history + owner's `ROUND0B_PLAN.md`, `ROUND0_INPUTS.md` §8, `SPEC_DRAFT_v2.md`).
**Cause of the missing draft (as far as known, F-01/F-02):** `SPEC_DRAFT_v1.md` referenced by the Round 0 plan was never committed to the repository (agent's `find`/`git ls-tree` and the owner's `ls` both showed it absent), so Round 0's SPEC was reconstructed without it; the owner then had the draft corrected with the supervising chat as `SPEC_DRAFT_v2.md` and placed it in `docs/maple/` before Round 0b. v2 is now the syntax source (never edited).
**Current milestone:** B1 DONE (`docs/maple/SPEC_REBASE.md`: every draft construct + example block in a row, no row without a resolution; 9 rows marked `agent → B2`). Last commit before this step: `174ba30`.
**Next actions:** B2 rewrite `SPEC.md` on the draft (D018) → B3 golden rework (coverage matrix, draft-syntax inputs, line-correspondence check per O-12, move CODEGEN_NOTES to docs/maple/) → B5 (THIRD_PARTY_NOTICES, BACKLOG, OWNER_CHECKS, rename-count reconciliation) → B6 (Mint-git: prefer removing the cause, I-11) → B4 (REPLICATION_DESIGN per O-15) → B3(c) remaining features → B7 `ROUND_SUMMARY.md` + closeout.
**Rules in force:** ROUND0_PLAN §4 hard rules EXCEPT Mint-untouched (I-11: `docs/MINT/` editable, log every file touched in DECISIONS); decision autonomy I-12 (every decision logged with what/why/alternatives/overrule); precedence owner inputs > spike > draft v2 > everything; save after every sub-step (resume + commit + push); gate per milestone; no facts from memory; skip-log-continue.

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

## Owner verification (R0-01..R0-10 — what the owner must run)

- [ ] R0-01 `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo EXIT=$?` → EXIT=0 (needs the D015 prep: `bash scripts/prepare-mint-git.sh` once; CI runs it automatically).
- [ ] R0-02 PR review of this branch (not merged, not on main).
- [ ] R0-03 SPEC syntax acceptance: §5 brace bodies, §4.2 query terms, §7 @schedule shape, §13 provisional diagnostics.
- [ ] R0-04 jecs behaviour beyond the spike: none claimed without a `run:` line in ROUND0_SPIKE.md C.
- [ ] R0-05 Q15 side table spot-check vs official docs (spike has the fetched table, last_updated 2026-12-09).
- [ ] R0-06 golden review: `maple/golden/*/expected.luau` readable per CODEGEN_NOTES conventions.
- [ ] R0-07 runtime review: `maple/runtime/*.luau` + `REPLICATION` claims (no replication prototype was promised).
- [ ] R0-08 instances: no id tables — grep `InstanceRef` in maple/.
- [ ] R0-09 golden harness exists (`maple/codegen/golden_harness.luau`) and is fixture-labelled.
- [ ] R0-10 cut list: MINT_AUDIT §cut order + CODEGEN_NOTES gaps + RENAME_PLAN deferred collision check.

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
