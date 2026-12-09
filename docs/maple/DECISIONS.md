# Maple decisions (never rewritten; numbered D001…)

Format per `AGENT_WORKFLOW.md` §3.2: question, options with evidence, choice, reason, what it affects, what is still unknown. Superseded text gets a dated note pointing at the new entry.

## D001 — CI workflows for this repository (2026-12-09, M0)

- **Question:** Mint's workflows ship at `docs/MINT/.github/workflows/{ci.yml,site.yml}`; GitHub only executes workflows from the repository-root `.github/workflows/`, and the repo has had **0** workflow runs (`gh api …/actions/runs` → `total_count: 0`). The plan requires reporting the real CI state of the final head per job, and rule 8 allows minimal workflow changes logged as decisions.
- **Options:**
  1. Do nothing → no CI ever runs; the closeout can only say "no CI exists".
  2. Copy Mint's `ci.yml` to the root with the smallest possible adaptation (job/step `working-directory` pointed at `docs/MINT/`), plus one new `maple` job that runs the Maple gate; do **not** import `site.yml` (it deploys GitHub Pages, which this repo has not enabled — `gh api repos/I3yne/Maple` → `has_pages: false`; its jobs would skip anyway).
  3. Write a fresh CI from scratch (more change, more risk).
- **Choice:** **Option 2.**
- **Reason:** Keeps Mint's checks (format, clippy, tests on Linux+Windows, catalog, Zed, docs site build) actually running for the imported code — that is what "the imported Mint gate must not change" can be verified against — while adding the Maple gate. `site.yml` (deploy) is deliberately not imported: it is a publish step, not a check, and Pages is off.
- **What it affects:** new root `.github/workflows/ci.yml`; Mint's own workflow files under `docs/MINT/` stay byte-identical (read-only reference).
- **Still unknown:** whether every adapted job is green on GitHub's runners (full network there: pinned rustup, release assets, crates.io). Any red job other than none is mine to fix or report.

## D002 — Gate location and composition (2026-12-09, M0)

- **Question:** The plan names the gate `scripts/check-all.sh` "it exists from Mint", but the Mint import lives entirely under `docs/MINT/`, so Mint's gate is `docs/MINT/scripts/check-all.sh` and there is no root `scripts/`.
- **Options:** (a) use Mint's script directly as the Maple gate; (b) create a root `scripts/check-all.sh` that runs Mint's gate as one step and adds Maple's own checks (golden, runtime, mutation self-tests, generated-file freshness) as further steps.
- **Choice:** **(b).** Mint's script stays untouched (rule 5); the root script composes it with Maple checks. The required invocation `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` therefore runs from the repository root and covers everything.
- **Reason:** rule 6 (one gate runs everything) plus rule 5 (Mint untouched).
- **Affects:** `scripts/check-all.sh` (new), CI job `maple`.
- **Still unknown:** whether the Mint sub-gate passes in this sandbox with the bootstrap toolchain (Rust 1.97.0 fallback vs pin 1.99.1). Recorded as a finding if it does not; the closeout reports the real result either way.

## D003 — Tool bootstrap path (2026-12-09, M0)

- **Question:** How to get rustc/cargo, luau-lsp, Lune and Rojo in a sandbox where crates.io, static.rust-lang.org and GitHub release assets are blocked (spike A2).
- **Evidence:** Mint already documents this exact situation: `docs/MINT/scripts/setup-tools.sh` (restricted-egress fallback: Rust 1.97.0 from PyPI wheels via `scripts/bootstrap-offline.py rust`; Git-source vendor tree `bootstrap-offline.py crates` when `MINT_SANDBOX_OFFLINE=1`; luau-lsp built from source by `scripts/build-luau-lsp.py`; Lune/Rojo from a checksum-verified mirror repository).
- **Choice:** run Mint's own `setup-tools.sh` with `MINT_SANDBOX_OFFLINE=1` and `MINT_ALLOW_TOOL_FALLBACK=auto` — i.e. use Mint's documented fallbacks rather than inventing a new path.
- **Reason:** these are Mint's owner-approved sandbox fallbacks (`docs/MINT/README.md:175`, `DECISIONS.md` D003 of Mint); inventing another path would create untracked facts.
- **Affects:** tool versions recorded in spike A5; anything that depends on exact pins is labelled accordingly (e.g. luau-lsp analysis results may be from a source build — recorded per run).
- **Still unknown:** whether the bootstrap completes in the time available (luau-lsp compiles from source).

## D004 — Structural mutation inside query loops (2026-12-09, M0 Q12)

- **Question:** The draft pattern `e.remove(Burning)` inside a `for e in query` loop — what does the language promise?
- **Evidence:** spike `maple/spike/q12_iter_safety.luau` + `q15_followups.luau`: removing/deleting/adding on the **current** entity mid-loop is safe in all tested cases (no skips, no double visits, no errors); removing a **different** entity's component mid-loop is **unsafe** (one entity skipped, one visited twice); new matching entities do not join a running loop; jecs defers nothing (operations apply immediately).
- **Choice:** The spec supports mutating/removing the **current** entity inside its own loop; mutating **other** entities' components inside a loop is documented as unsafe with the workaround (collect, apply after the loop). The compiler does not buffer or reorder silently (readable-output rule).
- **Affects:** `SPEC.md` iteration-safety section, `CODEGEN_NOTES.md`, docs warnings. **Unknown:** behaviour of every other structural op combination (logged in BACKLOG).

## D005 — Priority-based RunService APIs are not `schedule` targets (2026-12-09, M0 Q15b)

- **Question:** Should `schedule` map to `BindToRenderStep` / `BindToSimulation` / `BindToAnimation` (the priority/frequency callbacks)?
- **Evidence:** official RunService page (fetched 2026-12-09): these take integer priorities with engine-defined tie-breaking ("randomly pick one to run first" for BindToRenderStep) and fixed frequencies.
- **Choice:** **No.** `schedule` names events only. Priorities would contradict O-05 (no promised order inside a phase) and add a second ordering system; fixed-frequency stepping is covered by Maple's fixed-timestep feature instead.
- **Affects:** SPEC `schedule` grammar/semantics. **Unknown:** whether users will later want frequency-limited handlers → BACKLOG.

## D006 — `Rollback` is a usable `schedule` target, `Misprediction` and `RobloxGuiFocusedChanged` are not (2026-12-09, M0 Q15c)

- **Question:** Mint permanently gates all three (`data/events.json` `gated` list); the owner requires `schedule` to cover every **usable** RunService event.
- **Evidence:** Mint's Studio verification 2026-11-05 (0.745) in `docs/MINT/docs/roblox-runservice-events.md`: `Misprediction` **cannot connect** from game code (capability `PluginOrOpenCloud`) → unusable; `RobloxGuiFocusedChanged` is `RobloxScriptSecurity` → unusable; `Rollback` **connects on both sides** but was never observed firing. Official page fetched 2026-12-09 confirms `Rollback` exists with `Security: None` and `time: double`.
- **Choice:** `schedule` may name **8 events**: the 7 Mint exposes + `Rollback` (sides: both, per Studio connect test; caveat documented: no observed producer, handler may never fire). Naming `Misprediction` or `RobloxGuiFocusedChanged` is a compile-time diagnostic. This **supersedes Mint's gating for Maple** (Mint's own behaviour is untouched — it is a Maple decision about Maple's surface).
- **Affects:** SPEC `schedule` coverage table, M4 scheduler event table, M3 golden feature 6 (one schedule per usable event).
- **Unknown / owner review:** whether the owner wants `Rollback` excluded like Mint did (it is listed in the SPEC "Needs owner decision" if so — provisionally included).

## D007 — Git-history-dependent Mint checks: prefetch instead of edit or drop (2026-12-09, M0 A4/CI)

- **Question:** The import squashed Mint's history into one commit, so Mint's own `zed_check.py` `check_rev` (and the `Zed extension` CI job's "Grammar, queries and manifest" step) fail with `rev <hash> is not a commit of this repository`. Mint's files must not be edited (rule 5); the plan allows minimal workflow changes for repository-settings failures (rule 8).
- **Evidence:** CI run 48403246880 annotations (Zed extension job): `git fetch --depth 1 origin 8c1e258f4717be96ec121c0d10c6ecac8ce6d758 failed … not a commit of this repository`. Local check: `git fetch --depth 1 https://github.com/I3yne/Mint 8c1e258…` succeeds and `git cat-file -e` then passes (run above).
- **Choice:** Before checks that need it, **prefetch the grammar commit from the upstream Mint repository** (`git fetch --depth 1 https://github.com/I3yne/Mint <rev-from-zed/extension.toml>`) — in the adapted CI jobs (maple + zed) and documented for the local gate. Additionally the Maple-gate CI job runs `docs/MINT/scripts/setup-zed-tools.sh` because `zed_check.py` exits 2 without the Python tree-sitter binding (its own documented contract).
- **Reason:** no Mint file changes, no job dropped, and the check keeps its real meaning (the grammar tree in this repo must match the commit Zed builds).
- **Affects:** `.github/workflows/ci.yml`, `docs/maple/OWNER_CHECKS.md` (local pre-step), gate runs.
- **Unknown:** whether every other `zed_check` check passes in this layout (observed in A6).
