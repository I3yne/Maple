# How we work with the coding agent (portable method)

Copy this file to `docs/AGENT_WORKFLOW.md` in the new project, and create the other files in section 2. Names and paths are examples taken from the Mint project; rename them if you like, but keep one name per purpose and tell the agent where they are.

## 0. The one idea behind everything

The agent starts every chat with **no memory**. The repository is its memory. Anything that is not written in a file in the repo, the agent does not know and will guess. So the method is: rules, plans, decisions and results all live in files; each prompt only points at the files and states the task. The owner (the person) decides, tests on real tools and merges. The agent plans nothing alone, merges nothing alone and never says something is verified that it did not run.

Roles:
- **Owner:** decides scope and design, runs the things the agent cannot (the real editor, the real game engine or Studio, real package managers, the owner's own machine), reports results, merges.
- **Agent:** reads the files, does the work on a branch, writes evidence and results into the files, reports honestly what was and was not verified.
- **Supervising chat (optional):** a separate chat that helps the owner write plans and prompts and reads the agent's reports critically. It does not write code in the repo.

## 1. Rules that every prompt and plan inherits

1. **Honesty.** Say what is known, label what is only possible, never state a cause or a fix as fact when it is not. Certainty labels for diagnostics and for findings: `definite` / `probable` / `possible` (only `definite` may carry an automatic fix).
2. **No facts from memory about tools.** Anything about a tool, library, editor, engine or protocol comes from its official docs, its source, or a run in the sandbox. Otherwise write "unverified". Command output shown in docs comes from a real run or is labelled "not run here".
3. **Evidence before design.** Every round starts with a spike (M0) that answers the riskiest questions with experiments and records them with file references. If the spike contradicts the plan, the spike wins and the change is logged.
4. **Red first.** For every bug there is a test that fails on the current code and passes after the fix, or a written reason why none can be made.
5. **Compatibility.** Existing commands, outputs and exit codes keep working unless a decision says otherwise. Characterization tests ("golden" tests that pin today's behaviour) are written before changing behaviour.
6. **One gate.** One script runs everything (format, lint, tests, generated-file freshness, docs build, self-tests). Run it as `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` (fish) and report the exit code plus a grep of failures. Scripts that run the project's own program must use the binary built from this tree, never one found on PATH.
7. **Never claim green without checking.** Report the real CI state of the final commit from the CI system, per job. List any accepted red job in the plan, with its exact name; anything else red is the agent's to fix or report.
8. **Decide small things yourself.** The agent decides design details from the plan and earlier owner answers, records the choice and reason in `DECISIONS.md`, and asks the owner only if a choice would break existing behaviour or contradict a decision already made.
9. **Do not stop early.** Finish every milestone in one run. A summary, a green CI or a milestone boundary is not a stopping point. If something cannot be done (needs a real tool the sandbox does not have, or a decision the agent does not have), skip it with a logged reason and list it in the closeout. Never end a message with an offer to continue.
10. **Merging.** The agent does not merge, except when the owner explicitly authorizes one named PR in the prompt. Merge style is decided per project (Mint: merge commit only, never squash or rebase, because another file pins a commit). The agent never touches `main` directly and never deletes branches.
11. **Docs stay true.** When behaviour changes, every sentence in the docs that is now false is fixed in the same round. Generated references come from data files and have a `--check` mode in the gate.
12. **Scope.** Only the task of the current prompt. Ideas outside it go to `BACKLOG.md`, not into the code.

## 2. Files that must exist in the project

| File | What it is | Agent reads | Agent writes |
|---|---|---|---|
| `docs/AGENT_WORKFLOW.md` | this file: the method and the rules in section 1 | at the start of every chat | only if the owner asks to change the method |
| `docs/IMPLEMENTATION_PLAN.md` (section 0 = operating rules) | the long-lived plan and project rules: goals, non-goals, architecture in one page, environment limits | at the start | when the project's goals or non-goals change, with a DECISIONS entry |
| `docs/PROGRESS.md` | the resume point and the history (see 3.1) | first, every chat | after every step |
| `docs/DECISIONS.md` | numbered, never rewritten history of decisions (see 3.2) | before designing | whenever a choice is made |
| `docs/ROUNDn_PLAN.md` | the plan for one round, written by the owner or supervising chat (see section 5) | the task file | only dated addenda when something it said turns out wrong |
| `docs/ROUNDn_INPUTS.md` | facts the owner observed with real tools, plus lists carried to the next round; facts only | at the start of the round it feeds | when the owner reports new observations (agent records them verbatim) |
| `docs/ROUNDn_SPIKE.md` or `ROUNDn_FINDINGS.md` | M0 evidence: each fact with a file reference or a run | while designing | in M0 |
| `docs/BUGHUNT.md` | cumulative bug-hunt log: method, counts, defects with the test that covers each, what was looked at and found clean, what could not be fixed | before a hunt | during a hunt |
| `docs/OWNER_CHECKS.md` (or per-tool files such as `ZED.md`, `STUDIO_TODO.md`) | manual checks for things headless runs cannot verify, each with an ID and a status | when closing a round | adds checks, records the owner's results |
| `docs/BACKLOG.md` | deferred items, known limits, ideas, each with a reason and where it came from | when planning | when it finds or defers something |
| `docs/VERIFIED.md` or a data file that drives a "what is verified" page | per feature: verified by whom on what, or not verified | when documenting | when the owner reports a verification |
| `scripts/check-all.sh` | the gate | runs it | extends it with new checks |
| `scripts/*selftest*` | mutation self-tests: each check must be shown able to fail | runs it | one mutation per new check |
| `tests/` golden and characterization files | pinned behaviour | runs | updates only deliberately, logged in DECISIONS |
| CI workflow file | what CI runs and when (note when it does not run, for example only on pull requests and pushes to `main`) | reads | changes only if clearly the cause of a CI problem; logs it |

If the project is bilingual or has generated reference pages, add a translation status file (which pages are reviewed by a human) and a rule for what stays in one language.

## 3. Formats

### 3.1 `PROGRESS.md`
- **Top of file: "Resume point"**: branch, last commit, last milestone done, the next step, anything half-done, known red CI jobs. A new chat must be able to continue from this alone.
- One section per round: the milestone checklist (updated after every step), then at the end:
  - **Status table:** milestone | what | commit | proof (gate log name and EXIT, test names, CI run).
  - **Owner verification:** the owner's results, item by item, pass/fail/partial, with the observations verbatim.
  - **CI record:** the real result per job for the final commit.
  - **Closeout:** see section 7.

### 3.2 `DECISIONS.md`
One entry per decision, numbered `D001`, `D002`, ... in order, never edited afterwards except by a dated addendum or by a new entry that says "Supersedes Dnnn". Each entry: the question, the options considered with evidence, the choice, the reason, what it affects (code, tests, docs), and what is still unknown. Superseded text elsewhere gets a dated note pointing to the new entry.

### 3.3 Findings and spike files
Each finding: the claim, the evidence (command and output from a real run in a temp directory, or file and line of the source read), the classification (bug / by design / missing feature / environment / unknown), and the test that covers it.

## 4. Round lifecycle

1. The owner (with the supervising chat) writes `docs/ROUNDn_PLAN.md` and commits it to `main`. Facts from earlier rounds go in `ROUNDn_INPUTS.md`.
2. The agent creates a **new branch from the latest `main`** and a **new pull request** (unless the owner says to continue on the existing branch because the previous PR is not merged yet).
3. M0: spike and inventory. Then the milestones in order, each with its full gate, a commit and a push, and a check of the real CI.
4. Closeout in `PROGRESS.md` and in the final message. The agent stops. It does not merge.
5. The owner runs the gate on their own machine (after installing the freshly built program, never before), runs the manual checks, and reports results as `ID: pass/fail/partial` with real output.
6. Failures go back to the agent as one message (see 6.3); the agent fixes them on the same branch.
7. The owner merges (or authorizes the agent to merge, see 6.4). The agent then verifies `main` from real output (merge commit with two parents if that is the rule, CI on `main`, anything else the project pins).
8. The next round starts from the merged `main`.

## 5. Round plan template (`docs/ROUNDn_PLAN.md`)

1. Title and one paragraph: what the round does and what it does not.
2. **Read first:** the list of files the agent must read, in order.
3. **Honesty rule** restated in one line, plus the project facts the round depends on.
4. **Why / starting evidence:** the owner's observations, exact error messages, example code. Causes are labelled hypotheses.
5. **Rules (hard):** branch and PR, merge rule, accepted red CI job (exact name), compatibility, gate command, no facts from memory.
6. **Milestones:** M0 spike first, each with an **Acceptance** line that can be checked. Priority order and what to cut first if the budget runs short.
7. **Deferred / not in this round.**
8. **Owner checks:** short numbered list of what only the owner can verify, with commands where safe (always in a throwaway directory for anything that writes or deletes).
9. **Process and closeout sections** (see section 7).

## 6. Prompt templates

### 6.1 Start a round (new chat or "continue" button creating a new branch)
```
<Previous round> is merged. Next task: Round N, on a NEW branch from the latest main, with a NEW PR. Do not touch main and do not merge. Do not stop between milestones and do not end with an offer to continue.
First: git fetch; make sure your branch contains docs/ROUNDn_PLAN.md. If it is missing, tell me instead of guessing.
Read docs/AGENT_WORKFLOW.md and docs/ROUNDn_PLAN.md and follow them. Key rules for this round: <3 to 8 bullets copied from the plan: the riskiest points, what must not break, what is out of scope>.
Run the full gate as `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` per milestone. Report the real CI state of the final head; do not claim green without checking.
Final report uses the closeout sections in the plan.
```

### 6.2 Keep going (agent stopped early)
```
Continue on this same branch. <Last milestone> is accepted. Do not stop after a milestone and do not end with an offer to continue: do <remaining milestones> in one run. If something cannot be done, skip it with a logged reason and list it in the closeout. Scope is this round only.
```

### 6.3 Fix after the owner's test
```
Owner results for Round N (branch <name>, PR #<n>). Most checks passed. Fix the failures below on this same branch. Do not merge. Do not start another round.
WHAT FAILED: <for each: what the owner did, the exact output or message, what was expected>.
OWNER'S READING (a hypothesis, verify it): <the owner's guess if any>.
Step 1: reproduce with a test that fails first. Step 2: fix. Step 3: <anything the owner decided, stated as decisions>.
Keep every sentence in the docs true. Full gate, commit and push, real CI of the final head. Closeout: root cause per item, the test that now covers it, what could not be verified, the owner checks to repeat.
```

### 6.4 Authorize one merge
```
Round N is verified by the owner on real tools and the owner now explicitly authorizes you to merge PR #<n>. This is an exception to the standing "do not merge" rule, only for this PR, only with <merge style>. Do not start another round. Do not delete any branch.
Step 1: record the owner's results in docs/PROGRESS.md (list them) and commit to the PR branch; wait for CI (accepted red job: <exact name>; anything else red: stop and report instead of merging).
Step 2: merge. If the CLI fails on a known tool error, use the REST endpoint.
Step 3: verify main from real output (merge commit shape, CI on main, any pinned reference still reachable) and report. Stop there.
```

## 7. Closeout template (final message of every round)

1. Status table per milestone: commit, decision number, proof (gate log and EXIT, tests, CI run).
2. Root cause per owner-reported problem, and the test that now covers it.
3. What changed (code, docs, checks added), with counts where counts exist (examples: keywords documented N of M; mutation tests N; cases run N).
4. Exit codes or public interfaces changed (should normally say "none").
5. **Not verified here** (needs the real editor, engine, package manager, other OS, the owner's machine) and **skipped / cut**, each with the reason.
6. Real CI state of the final commit, per job.
7. The exact owner checks to run next, as IDs (`Rn-01`, `Rn-02`, ...), with commands.
8. Questions for the owner (only genuine ones; "none" is fine).

## 8. Owner-check protocol

- The agent writes the checks in `OWNER_CHECKS.md` with IDs, steps, and the expected result, in the order the owner should run them. Anything that writes or deletes runs in a throwaway directory (`cd (mktemp -d)`).
- Always in this order: install the freshly built program, run the gate with the log redirect, run the manual checks. (A stale program in PATH once made a correct build look broken.)
- The owner reports `ID: pass/fail/partial` plus the real output or a screenshot. The agent records each result in `PROGRESS.md` ("Owner verification") and updates the verified-features data.
- Things the agent can never verify must stay labelled "not verified" until the owner reports. A headless green result is necessary but not sufficient.
- If a live tool is flaky or silent, add or use a trace/log facility so the owner can capture what the tool actually sent; the agent documents the capture steps.

## 9. Environment facts and failure modes seen so far

| Situation | What to do |
|---|---|
| The sandbox cannot reach some hosts (for example the main package registry, a vendor's servers) | Use only what is installed or reachable; write hand-made fixtures labelled as hand-made; leave real-service checks to the owner |
| The sandbox is reset mid-round and local work is lost | Work is only safe once pushed: commit and push after every step; after a reset, fetch, restore from the remote, and say what was lost |
| The sandbox's tool versions differ from the owner's | Record both; make checks robust or label the limit |
| CI does not run on branch pushes (only on PRs and `main`) | Open the PR early, check CI after each push, and say if no run exists |
| A CLI command for editing the PR fails on a known service error | Use the REST endpoint; if that fails, write the text to a file for the owner to paste |
| The agent stops after a milestone or asks permission | Use prompt 6.2 and keep the "do not stop" rule in every plan |
| The agent asks a design question it could decide | Rule 8; answer once and add "decide yourself, record it in DECISIONS" |
| The owner's gate fails but CI is green | First suspect a stale program in PATH or different tool versions; do not edit tests to pass |
| A real data-loss risk found by the owner on a real tool | Treat as a bug with a red test first; fix the code, then update docs with a plain, unmissable warning |
| An accepted flaky CI job | Name it exactly in the plan; do not touch it unless asked |
| Several accumulated observations | Collect them into one message (6.3) rather than many small ones |

## 10. Adapting this to a game project

- The "program under test" may be the game or a tool that builds it. Keep rule 6 (one gate script) even if the gate is small at first: format/lint, unit tests, a build, and any generated-file checks.
- The agent cannot run the engine or Studio. Anything that depends on them goes in `OWNER_CHECKS.md` as manual checks, and in-engine probes (scripts that print `RESULT <id>: PASS|FAIL|PARTIAL|SKIP ...` and a summary line) are the way to bring results back from the engine in a form the owner can paste. Each probe fix needs a negative control (a version that is supposed to fail).
- While the owner plays and tests, the agent can work on a branch on tasks that need no engine: tooling, docs, generators, tests, refactors with characterization tests. Use a plan file and prompt 6.1 for each task, and keep `BACKLOG.md` as the queue the owner picks from.
- Problems the owner finds while building the game are the best input for the next round: record them in `ROUNDn_INPUTS.md` as exact messages, short reproducing code and what was expected, then use prompt 6.3.
