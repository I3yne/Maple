# OWNER_CHECKS.md — every owner verification with an ID

Moved out of `PROGRESS.md` (Round 0b B5). IDs are stable: `R0-*` come from the
Round 0 report, `R0b-*` from `ROUND0B_PLAN.md` §6. Run them in order; R0b-01 is
the gate. No Roblox Studio check is needed for this round (ROUND0B_PLAN §6).

## Round 0 checks (still open unless noted)

- [ ] **R0-01** `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"`
  then `git status --short` (must print nothing). *Fresh-sandbox note (0b):* a
  new clone needs `MINT_SANDBOX_OFFLINE=1 MINT_ALLOW_TOOL_FALLBACK=auto bash
  scripts/setup-tools.sh` (in `docs/MINT`) and `bash
  docs/MINT/scripts/setup-zed-tools.sh` (python tree-sitter binding; the gate
  errors with a pointer if missing). No git prep step anymore: the grammar
  rev check fetches into its own git-ignored cache (D032) — that one fetch
  needs network to github.com on a cold cache; offline with a warm cache
  (`docs/MINT/tools/zed-mint.git`) the gate still runs.
  Round 0 head `9fc79df`: EXIT=0. Round 0b head: see `PROGRESS.md`.
- [ ] **R0-02** PR review of this branch (not merged, not on main); check
  `vendor/jecs` against the owner's Wally install (version and files) and read
  the license named in `THIRD_PARTY_NOTICES.md` against the real
  `vendor/jecs/LICENSE` file (sources disagree — vendored file wins,
  ROUND0_INPUTS §7).
- [ ] **R0-03** SPEC syntax acceptance — **superseded by R0b-02** (the spec was
  re-based on the draft in B2; the old §5/§4.2/§7/§13 pointers named v1's
  sections).
- [ ] **R0-04** jecs behaviour beyond the spike: none claimed without a `run:`
  line in `ROUND0_SPIKE.md` (now includes Q17 and the B3d line study).
- [ ] **R0-05** Q15 side table spot-check vs official docs (spike has the
  fetched table, last_updated 2026-12-09) — carried over; cheap to redo against
  the live RunService page.
- [ ] **R0-06** golden review: `maple/golden/*/expected.luau` readable per
  `CODEGEN_NOTES.md` conventions (now 21 directories; B3d packed the preludes
  tightly — the compression lines are the thing to eyeball).
- [ ] **R0-07** runtime review: `maple/runtime/*.luau` + `REPLICATION` claims
  (no replication prototype was promised; design only in B4).
- [ ] **R0-08** instances: no id tables — grep `InstanceRef` in `maple/`.
- [ ] **R0-09** golden harness exists (`maple/codegen/golden_harness.luau`),
  fixtures labelled, and now includes `checkLines` (O-12).
- [ ] **R0-10** cut list: `MINT_AUDIT.md` §cut order + `CODEGEN_NOTES.md`
  gaps + `RENAME_PLAN.md` deferred collision check (also in BACKLOG.md).

## Round 0b checks

- [ ] **R0b-01** Full gate + `git status --short` (same as R0-01; report both).
- [ ] **R0b-02** Read `SPEC_REBASE.md`: is every row's resolution what you
  want? Then read `SPEC.md` sections with the syntax you care most about
  (queries, schedule, hooks, events) and answer the "Needs owner decision"
  list (N7–N9, SPEC §14).
- [ ] **R0b-03** Look at three `expected.luau` files (query loop — e.g.
  `16-query-ops`; hooks — `18-hooks`; schedule — `20-q15-schedule`). Then read
  the line-correspondence section of `CODEGEN_NOTES.md`: does the rule match
  what you meant by "like Mint"?
- [ ] **R0b-04** The Round 0 checks that are still open: **R0-05** (RunService
  table vs the official docs), **R0-02** (license), plus anything you keep from
  R0-04..R0-10 above.
- [ ] **R0b-05** Read `ROUND_SUMMARY.md`: overrule any high-importance
  decision you disagree with (tell the supervising chat the decision ids).

## Round 1 checks (R1-01…R1-05, ROUND1_PLAN §4)

- [ ] **R1-01** `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"`
  and `git status --short`; report exit code, time taken, failures.
  (Head of this round: see `PROGRESS.md` — the gate has been run green
  at every milestone; re-run it on the final head.)
- [ ] **R1-02** *(replaced for M2 — shorter list)* Open the already-built
  example in Roblox Studio per `docs/maple/STUDIO_CHECK.md` and report each
  step **S1–S6** as `S#: pass/fail` with the real output text (expected S5
  line: `hostile entered:100`). The build, `rojo build`, and the
  fake-DataModel boot are gate-verified (R1-01 log) — no build commands to
  re-run.
- [ ] **R1-03** Read three compiled outputs (the example's query loop, hooks,
  schedule) next to their `.mple` source: is the Luau readable? Are line
  numbers in a Studio error message the same as in your `.mple` file?
  (Provoke one error on purpose as `STUDIO_CHECK.md` says.)
- [ ] **R1-04** Read `ROUND_SUMMARY.md`; overrule decisions by id.
- [ ] **R1-05** `maple check` on a file with an error you write: does the
  message point at the right `.mple` line?
