# Maple progress

## Resume point (updated after every sub-step)

_Where to continue. Update this after every sub-step. Never ask the owner; the owner's `continue` resumes here._

**Current step:** M3 golden output in progress. M0–M2 and M4 modules are DONE (see Actions below).
**Next actions:** (1) collect the background root gate at `/tmp/gate.log` (A6 re-run + M2 gate; it was in
Mint's slow `lsp real` tests and predates the new maple tests — re-run the gate at M4 closeout to cover
them); (2) M3: `maple/codegen/` harness + 12 feature dirs (input.mple, expected.luau, test.luau) +
CODEGEN_NOTES.md; (3) M5 RENAME_PLAN.md; (4) M6 housekeeping + closeout report (plan §6).
**Rules in force:** no compiler code; Mint read-only; gate = `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo EXIT=$?`;
never claim green without the real exit; skip-with-reason + record small choices in DECISIONS.md.

## Round 0 status table

| milestone | deliverable | status |
|---|---|---|
| M0 spike | `maple/spike/` q01–q15 + `ROUND0_SPIKE.md` (A1–A7, B1–B3, C Q1–Q15, D); `DECISIONS.md` D001–D016 | DONE |
| M0 A6 gate | root `scripts/check-all.sh`; Mint gate reached `zed_check` (19/20 → D015 nested-repo fix → zed green); full green run: see Closeout | DONE (see Closeout for the final EXIT) |
| M1 audit | `docs/maple/MINT_AUDIT.md` (16 dirs, 88 src files, 82 scripts, 15 runtime modules, 10 stages, 30 fixture dirs, cut list) | DONE |
| M2 spec | `docs/maple/SPEC.md` (O-01..O-11 mapped, EBNF, claims C1–C24, diagnostics MAPLE05xx, needs-owner N1–N6); draft absent — provenance noted | DONE |
| M3 golden | `maple/golden/01..12/` (input.mple + expected.luau + test.luau), `maple/codegen/{golden_harness.luau,CODEGEN_NOTES.md}` — 12/12 green under Lune | DONE |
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

(pending)
