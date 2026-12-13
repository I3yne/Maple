# Maple: instructions for Claude Code

Maple compiles `.mple` files (Luau-based ECS syntax) to readable Luau that runs on the vendored jecs (`vendor/jecs`). It is derived from the Mint project (`docs/MINT/`, reference snapshot).

## Read before working
- `docs/maple/AGENT_WORKFLOW.md` (method), then the current plan named in the prompt (`docs/maple/ROUND*_PLAN.md`).
- `docs/maple/ROUND0_INPUTS.md`: the owner's decisions (O-*) win over everything. `docs/maple/SPEC.md` is the language contract; `docs/maple/SPEC_DRAFT_v2.md` is never edited.
- `docs/maple/DECISIONS.md` is the only trusted decision list. Never reuse an id; every decision needs what, why, alternatives, how to overrule.
- `docs/maple/PROGRESS.md`: the Resume point at the top says where the last session stopped.

## Rules that matter
- Do not stop between milestones. Decide small things yourself and log them.
- Save progress after every sub-step: update the Resume point in `docs/maple/PROGRESS.md`, commit, push. A session can end at any time.
- Work on branch `claude-main`. Never merge. Never touch `main`.
- Do not edit `docs/MINT/`: copy what you need and change the copy.
- No facts from memory about jecs, Luau, Roblox, Rojo, Lune, luau-lsp, Wally, tree-sitter, LSP: verify from runs, vendored source or official docs, otherwise write "unverified".
- User-logic lines in generated Luau keep the `.mple` line numbers (O-12); declarations may move.
- Anything that parses but is not implemented must give a clear "not supported yet" diagnostic.
- Every new check needs a mutation self-test proving it can fail. Red test first for behaviour.

## Commands
- Gate (fast, Maple only): `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` (fish) or `echo "EXIT=$?"` (bash). Must end with a clean `git status`.
- Old full Mint gate (opt-in): `bash scripts/check-mint.sh`.
- Owner evidence collector: `bash scripts/owner-report.sh` writes `/tmp/owner_report.txt`.
- Decision summary: `bash scripts/gen-round-summary.sh` (and `--check`).

## Reports
The final message of a round follows `docs/maple/REPORT_FORMAT.md` (at most 60 lines, also saved under `docs/maple/reports/`). The owner does not read it; the supervising chat does.

## Machine limits
The owner's computer has little RAM: limit parallel build jobs when you can (look up the right cargo setting), avoid running heavy tools in parallel, and say so in the report if a step was skipped for memory reasons.
