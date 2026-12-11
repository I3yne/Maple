# Round 0b plan: fix-up of Round 0 (re-base the spec on the real draft)

Same branch (`round0-foundation`) and same PR (#1, open, not merged). No compiler is written in this round. The rules of `docs/maple/ROUND0_PLAN.md` section 4 (hard rules) and section 2 (honesty) still apply in full, including: do not merge, save progress after every sub-step in `docs/maple/PROGRESS.md` (resume point, commit, push), skip-log-continue, no facts from memory, gate per milestone, accepted red CI: none (the Windows timing flake of D017 stays recorded as it is).

**Two changes to the Round 0 rules (owner, ROUND0_INPUTS I-11, I-12):** (1) `docs/MINT/` is **not read-only**: the agent may edit anything in it when that helps (gate, checks, scripts, tests, docs). Log every Mint file you touch in a decision entry with the reason. Do not start the big work of Round 1 (removing the OOP front end, executing the rename) unless a milestone below needs it. (2) The agent decides most design details itself: each decision gets an entry in `DECISIONS.md` with what, why, the alternatives, and how to overrule it; and the round ends with `docs/maple/ROUND_SUMMARY.md` (see B7).

## 1. Why this round exists (evidence from the Round 0 report and files)

1. **The draft spec was never in the repo.** SPEC v1 was reconstructed from the plan and inputs alone. (The owner has since corrected the draft himself with the supervising chat: the syntax source for this round is **`docs/maple/SPEC_DRAFT_v2.md`**, which has a changelog from the original draft in its Appendix A. The original `SPEC_DRAFT_v1.md` may also be placed in the repo as an archive; if it is there, never edit it.) It differs from the draft, for example: blocks use `{ }` where the draft is Luau-based (`do ... end`, `on Update(dt) ... end`); `struct` is a record of fields where the draft's `struct` is an **entity template that lists existing components/tags**; the query markers are wrong (`-` is read-only and `+`/`?` are optional in the draft); the schedule file is `on Heartbeat { ... }` where the draft has `schedule Heartbeat { phases }` plus `enable Input` / `disable Input` statements and `PreStartup { files }`; entity hooks are `on construct Entity(e)` / `on destroy Entity(e)` in the draft but `on spawn/despawn` in SPEC v1; `emit ... to/except` is for `@remote` events with Players in the draft but `to all/server/client` in SPEC v1; `world Main { default = true }`, `@collection("Name") tag X`, `@linked component Rig: Model`, `relation DealsDamage: number` and `ChildOf(player)` pairs are different in SPEC v1. Several "Needs owner decision" items (N1, N2, N5) exist only because of this.
2. **Golden coverage does not follow the plan.** `maple/golden/` has `01-schedule 02-phases 03-queries 04-exclusions 05-collection 06-instance 07-fixed 08-exclusivity 09-side 10-startup 11-events 12-signal`. The plan's twelve features (world/component/tag/resource/registry; entity creation and set/add/remove/get/despawn; struct name check; query operators and `@cached`; `x -= v` rewrite; hooks; `observe`; relationships; and so on) are not obviously covered, and the `input.mple` files were written in the reconstructed syntax.
3. **M6 is incomplete:** `THIRD_PARTY_NOTICES.md` does not exist, and `docs/maple/` has no `BACKLOG.md` or `OWNER_CHECKS.md` (the checks are inside `PROGRESS.md`).
4. **`REPLICATION_DESIGN.md` v1** invented a project-file `net { allow, deny }` config instead of the draft's run-time `net.allow(e, player)` model.
5. **The owner added a requirement:** line correspondence like Mint for user logic (O-12 in `ROUND0_INPUTS.md` section 8). SPEC v1 only says "kept where cheap".
6. **`scripts/prepare-mint-git.sh`** needs a manual first step, uses `grep -oP` (GNU only), fetches from GitHub, and creates a nested `.git` inside `docs/MINT/`: effects on the root repository are not shown to be safe.

## 2. Read first

1. `docs/maple/ROUND0_INPUTS.md` (re-read: section 8 is new: F-01, O-12 to O-15).
2. `docs/maple/SPEC_DRAFT_v2.md` (**the syntax source; the owner places it before this round**) and, if present, `SPEC_DRAFT_v1.md` (archive only). v2's Appendix A lists every change from v1 with the owner decision behind it.
3. `docs/maple/SPEC.md`, `ROUND0_SPIKE.md`, `DECISIONS.md`, `PROGRESS.md`, `REPLICATION_DESIGN.md`, `docs/maple/CODEGEN_NOTES.md` (moved from `maple/codegen/` in B3e).

**Required-input rule (the one case where you stop):** if `docs/maple/SPEC_DRAFT_v2.md` is missing or empty at the start, write that in `PROGRESS.md`, tell the owner in one short message, and stop. Do not reconstruct it again.

## 3. Milestones

### B0. Bookkeeping
Record in `PROGRESS.md`: this round's start, the cause of the missing draft as far as known, the new resume point. Add D018 "spec re-based on the real draft" when B2 starts. **Clean up `ROUND0_SPIKE.md`** (the owner's copy still had leftovers): section A6 is an unfilled placeholder ("filled below / pending run") although the Round 0 report claims A1 to A7 are done: fill it with the real result of the unchanged-Mint gate after setup; replace the literal placeholders (`D0xx` in Q11, `MAPLE…` in Q15c) with the real decision numbers and codes; correct statements that are no longer true ("docs/MINT is read-only", "the draft is missing", the pointer to M2 reconstructing from plan/inputs).

### B1. Rebase table → `docs/maple/SPEC_REBASE.md`
One row per construct of the draft (go through the draft section by section: foundation, world, component/tag/resource, struct, entity creation/destruction/composition, multi-world, query declaration/operators/caching, relationships, systems/phase hooks, schedule, hooks, observe, events, signals, `@linked`, `@collection`, services/packages, replication, remotes). Columns: draft text (short, not a copy of long passages), how SPEC v1 treated it (same / different / absent / invented), resolution (draft wins / spike wins with finding id / owner decision id / needs owner decision), decision number if logged. The rule of precedence: owner decisions (ROUND0_INPUTS) > spike facts about jecs/Roblox > the draft > anything else. Where the draft contradicts a spike fact, keep the draft's intent, change the design only as far as the fact forces, and say so.

**Acceptance:** every construct and every example block of the draft appears in a row; no row without a resolution.

### B2. Re-based spec → `docs/maple/SPEC.md` (rewrite; keep v1 in git history only)
Rewrite `SPEC.md` on the draft: the draft's syntax and block style, Luau-based. Keep what is still right: the claims table C1 to C24 (re-tag after the rewrite, add new claims), the diagnostics list (renumber for the new constructs), the Q15 `schedule` coverage and side rules (translate to the draft's `schedule <Event> { ... }` form), O-01..O-11 and O-14, O-15 applied, multi-world (deferred) section, replication section pointing at the fixed design. Replace the provenance note by a short statement that the spec follows the draft. File sides follow O-16 (`@server` / `@client` / `@shared`, default shared; check Mint's own rules first and mirror them where sensible). Replace section 11's "line correspondence where cheap" by the O-12 rule (see B3).

Needs-owner-decision list: rebuild from scratch, only genuine forks, each with options, recommendation, downside.

**Acceptance:** `git diff` of `SPEC_DRAFT_v2.md` is empty (now meaningful); every example in the draft parses under the new grammar sketch (list any that does not, with the reason); every difference from the draft is justified in SPEC_REBASE.md; the grammar sketch includes the query lexing rule and the comma rule (O-04) written for the draft's `do ... end` style; each of O-01..O-15 has a visible status.

### B3. Golden rework (`maple/golden/`, `maple/codegen/`)
(a) **Coverage matrix** `docs/maple/GOLDEN_COVERAGE.md`: each of the plan's twelve features (ROUND0_PLAN M3) and each construct group of the re-based spec → the golden directory that covers it, or `MISSING`.
(b) Rewrite every existing `input.mple` in the draft syntax. Keep an existing directory only if it matches a feature of the matrix; log renames or removals.
(c) Add golden directories for every `MISSING` feature, in the plan's priority order (cut from the end): registry/world/component/tag/resource; entity creation and `set/add/remove/get/despawn` with default-world rewrite; struct name check; query operators and `@cached`; `x -= v` rewrite and table mutation; hooks including `on construct/destroy Entity`; `observe`; relationships; then the rest. Same rules as before: `input.mple`, readable `expected.luau` using the real `maple/runtime`, a Lune `test.luau`, mutation self-test.
(d) **Line correspondence (O-12).** First study Mint (evidence, file and line): what exact guarantee Mint gives about emitted lines, how its codegen and source map achieve it, its known limits and the tests that pin it. Write the finding in `ROUND0_SPIKE.md` as a new finding and a section in `CODEGEN_NOTES.md`. Then design Maple's rule: user-logic lines keep their numbers; declarations may be hoisted into the registry or reformatted, but hoisting or expanding must not shift later user lines (padding or same-line emission; an `entity { ... }` inside a function body must not shift following lines). Implement a **line-correspondence check in the golden harness** (the method is yours; it must fail when a golden's `expected.luau` shifts a logic line, proved by a mutation self-test) and apply it to every golden that has user logic. Constructs exempt from the check are listed in `CODEGEN_NOTES.md` with the reason.
(e) Move `CODEGEN_NOTES.md` to `docs/maple/` (plan location) and fix references; one copy only.

**Acceptance:** the matrix has no `MISSING` for features 1 to 8 of the plan (anything else may be cut, listed); every `input.mple` is valid under the re-based grammar; golden tests and the line check run in the gate; Mint's line-correspondence guarantee is documented with evidence or "could not be determined: reason".

### B4. Replication design fix → `docs/maple/REPLICATION_DESIGN.md`
Align with the draft (O-15): `@replicated` levels, `net.allow` / `net.deny` run-time visibility per entity and per component, default nobody, snapshot and cleanup semantics for `deny`, `@remote` events with `to/except`, transport-agnostic interface. Drop the project-file config. Keep the adapted security checklist (O-10) and the jecs facts table. Update the open questions. Design only.

### B5. Missing Round 0 deliverables
Also: the rename counts in `RENAME_PLAN.md` (for example `.mint` occurrences) and in `ROUND0_SPIKE.md` section D disagree (3945 versus 4986 in the Round 0 report): reconcile them, state the counting method in both, and keep one number.
`THIRD_PARTY_NOTICES.md` (new: jecs entry that follows the vendored `LICENSE` file text, plus the entries of what Maple keeps from Mint: look at Mint's own notices under `docs/MINT/` and the vendored Trove and SignalPlus), `docs/maple/BACKLOG.md` (everything deferred or found, each with its source: include the optional read/write conflict lint, multi-world, the SignalPlus integration that was cut, the `luau-lsp` baseline of `vendor/jecs`, the Windows timing flake of Mint's `strict_luaurc` test, the deferred collision check of the rename), `docs/maple/OWNER_CHECKS.md` (all checks with IDs: keep R0-01.. of the Round 0 report, add the R0b ones below; `PROGRESS.md` links to it instead of repeating).

### B6. Gate and the Mint-git script
Because `docs/MINT/` may now be edited (I-11), **prefer removing the cause**: change Mint's `zed_check` (or whatever needs a git clone of Mint's history) so that it works in this repository layout without a nested `.git`, and delete `scripts/prepare-mint-git.sh` if it is no longer needed; log it. If you keep the script instead: (a) `scripts/check-all.sh` calls `scripts/prepare-mint-git.sh` itself (idempotent), so the owner runs one command. (b) Show with evidence that after the script and after a full gate run `git status --short` at the repository root is empty and `git add -A` would stage nothing new (the nested `.git` inside `docs/MINT/` must not turn tracked Mint files into a gitlink or a change); if it does, change the design (for example a git directory outside the tracked tree) and log it. (c) Replace GNU-only constructs (`grep -oP`) by something that works on macOS and Linux, or state the OS requirement in `OWNER_CHECKS.md`. (d) State in the script header and in `OWNER_CHECKS.md` that it needs network access to GitHub, and what happens offline. (e) The flaky Windows timing test (`strict_luaurc::watch_brings_the_file_back_on_the_next_rebuild`, D017) may now be fixed (or removed with a logged reason) if that is cheap; if not, leave it in BACKLOG.

### B7. Closeout and round summary
Write **`docs/maple/ROUND_SUMMARY.md`** and repeat its two parts in the final message:
1. **Decision summary:** every decision of this round (and any Round 0 decision you changed), one line each: id, what was decided, why in one sentence, the main alternative, **importance for the owner (high / medium / low)** and where the full entry is. High-importance decisions first. Mark the ones that change syntax the owner wrote.
2. **Reading list:** an ordered list of what the owner should read next, each item with the file and section, why it matters, what to look for, and an estimated reading effort (short / medium / long). Put first what most affects the next round. Include what you would read yourself before Round 1.
Then the closeout sections as in the Round 0 plan section 9, with the real CI state per job of the final head.

## 4. Priority and what to cut first

Never cut: B0, B1, B2. Next: B3 (a), (b), (d), then B5, B6, B4, then B3 (c) features in plan order. Cut first: B3 (c) features after the first eight.

## 5. Deferred

The compiler (Round 1), executing the rename, multi-world, replication code, editor tooling, the docs site, Roblox Studio checks, the SignalPlus integration.

## 6. Owner checks (write them into `OWNER_CHECKS.md`)

- **R0b-01** `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` then `git status --short` (must print nothing). Report both.
- **R0b-02** Read `SPEC_REBASE.md`: is every row's resolution what you want? Then read `SPEC.md` sections with the syntax you care most about (queries, schedule, hooks, events) and answer "Needs owner decision".
- **R0b-03** Look at three `expected.luau` files (query loop, hooks, schedule). Then read the line-correspondence section of `CODEGEN_NOTES.md`: does the rule match what you meant by "like Mint"?
- **R0b-05** Read `ROUND_SUMMARY.md`: overrule any high-importance decision you disagree with (tell the supervising chat the decision ids).
- **R0b-04** The Round 0 checks that are still open (R0-05 RunService table vs the official docs, R0-02 license, others the agent keeps).

No Roblox Studio check is needed.
