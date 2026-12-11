# Round 1b plan: make the Round 1 compiler reachable by CI and runnable in Roblox

Round 1 built the compiler (M0 to M9). Problems found by the supervising chat from the report: (1) M4 to M9, the biggest part of the code, has no PR and no CI run (ROUND0_INPUTS F-05); (2) the compiled example is expected to fail in Studio at the first `require` (the agent's own note S6), so the owner must not spend a Studio session yet; (3) `luau-lsp` only checked syntax of generated code, not types; (4) the hand-written reading list in `ROUND_SUMMARY.md` disagrees with the generated ranking (it calls D038 and D039 `high`, the table ranks them `medium`).

Same rules as `ROUND1_PLAN.md` section 3 and `ROUND0_PLAN.md` section 4 (save progress after every sub-step, skip-log-continue, no facts from memory, red first, generated `ROUND_SUMMARY.md`, decisions with new unique ids, `docs/MINT/` not edited). New: O-23 and O-24 in `ROUND0_INPUTS.md` section 10.

## Read first
`ROUND0_INPUTS.md` (sections 9 and 10), `ROUND1_PLAN.md` section 4 (milestones), `PROGRESS.md`, `STUDIO_CHECK.md` (S6), `CODEGEN_NOTES.md`, `DECISIONS.md` D040 to D045.

## Milestones

### R1b-M0. Branch and CI hygiene (O-24)
State in your first message which branch you are on. Make the PR and CI follow the real head: push the commits to `round1-compiler` (fast-forward; if that is impossible, open a new PR from your branch and say why). Check CI **per job on the final head** at the end of every milestone, not only at the end. Record the result in `PROGRESS.md`. If a job is red, fix it before going on.

### R1b-M1. Roblox target (O-23)
Study how Mint's generated code and its Rojo layout resolve requires (evidence: files and lines, and the tests that pin it). Make `maple build` default to the Roblox target with the same approach; keep `--target lune` for the goldens, the gate and the headless tests. Evidence without Studio, all in the gate: (a) a Lune test that builds a fake instance tree from the example's Rojo project file (reuse Mint's `script`/`task` shim idea), loads the generated server boot module through instance requires, and runs one scheduler tick with fake services; (b) if `rojo` is in the sandbox, `rojo build` of the example project file must succeed; (c) a check that the Roblox-target output has no file-path requires. Every golden still passes on the Lune target; the line-correspondence check also runs on the Roblox-target output.

### R1b-M2. Example and Studio steps
Rebuild `examples/first-game` with the Roblox target and update `STUDIO_CHECK.md`: remove the S6 warning, keep only the steps that really need Studio, each with the exact expected output. Keep the list of "not verified here" honest.

### R1b-M3. Type check of generated code
Run `luau-lsp analyze` (new type solver flag, Q13) on the real output of every golden and the example, with the known vendored-jecs findings as the baseline. Classify every other finding (generated-code bug, runtime-module typing, test scaffolding) in `docs/maple/GOLDEN_DIFF.md` or a new `TYPECHECK.md`; fix compiler or runtime typing where the user's code would see the error; leave the rest listed with a reason. Put a zero-new-findings check in the gate if the tool is available there; otherwise say how it runs.

### R1b-M4. Summary and reading list
Generate the reading list from the data (importance and the `changes-syntax` lines) instead of by hand, so the two parts cannot disagree; keep the gate check. Add to the closeout the gate time of the final head.

### R1b-M5. Closeout
Update `OWNER_CHECKS.md`: R1-01, R1-03, R1-04, R1-05 stay; R1-02 (Studio) is replaced by the shorter list from M2. Final message as in `ROUND1_PLAN.md` section 8, with the real CI per job of the final head (O-24).

## Priority
Never cut: M0, M1, M2. Then M3, M4. Cut first: the Lune instance-require test only if `rojo build` plus the no-path-require check already prove the layout (log it).

## Deferred
Everything deferred in `ROUND1_PLAN.md` section 6; `maple watch` and `doctor`.
