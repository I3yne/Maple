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
