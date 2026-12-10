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

## D008 — Struct/entity name matching and annotation checks (2026-12-09, M2, O-01)

- **Question:** How does `entity slime { … }` find its struct, and does `local e: Slime = entity { … }` check anything?
- **Choice:** Name match **ignoring the case of the first letter** (`slime` ↔ `Slime`), per the supervising chat's reading the owner told us to log. Anonymous `entity { … }` has no struct check. **`local e: Slime = entity { … }` performs an explicit check** (annotation names a struct; provided components must fit the struct's fields; extra components are allowed).
- **Reason:** O-01 fixes by-name matching and leaves the annotation case to us; an annotation that silently means nothing would be a trap.
- **Affects:** SPEC §2.5, diagnostic `MAPLE0503`, M3 golden feature 3. **Unknown:** whether the owner wants first-letter-only case folding vs full case-insensitivity.

## D009 — Reproducible order inside a phase (2026-12-09, M2, O-05)

- **Question:** O-05 forbids promising an order inside a phase but requires the implementation to behave the same on every run.
- **Choice:** Sort handlers by `(file path lexicographic, line ascending)`; systems by their declaration site. Documented as an implementation detail with an explicit "do not rely on it" note.
- **Reason:** stable, cheap, no hidden state; matches "user who needs order declares another phase".
- **Affects:** SPEC §7.2/§7.5, M4 scheduler sort, docs. **Unknown:** nothing material.

## D010 — Built-in instance component name = `InstanceRef` (2026-12-09, M2, O-07)

- **Question:** O-07 leaves the built-in component name open (`Ref`, `InstanceRef`, …) and requires checking collisions with Roblox globals and the "component name = type name" rule.
- **Evidence:** `Ref` is a plausible user type name; `Instance` collides with the Roblox global `Instance`; jecs exports checked (B1/Q-list export table `jecs.luau:8229-8290`) — `InstanceRef` collides with none.
- **Choice:** **`InstanceRef`** (also the supervising recommendation).
- **Affects:** SPEC §10, M3 feature 12, M4 binding module. **Unknown:** none.

## D011 — Optional query terms are implemented with `get`, not a jecs modifier (2026-12-09, M2, Q4)

- **Question:** The grammar has `?T` (O-04 lists `?` as a prefix) but jecs has no optional term (Q4 run).
- **Choice:** Generate the loop over the required terms only and bind `?T` as `world:get(e, T)` (nil when absent). Read-only stays compile-time only (Q4: no jecs read-only).
- **Reason:** correct on stock jecs, readable output, no runtime hacks.
- **Affects:** SPEC §4.3, CODEGEN_NOTES (M3). **Unknown:** performance of `get` in hot loops (BACKLOG: measure).

## D012 — Side declaration is a file attribute (2026-12-09, M2)

- **Question:** The plan requires side-sensitive diagnostics but the draft (absent) defined no side spelling.
- **Choice:** `@server` / `@client` own-line or inline file attribute; neither = shared. `@world`/`@schedule` files may carry it too.
- **Reason:** follows Mint's side model (shared/server/client, `data/sides.json`) with the least new syntax.
- **Affects:** SPEC §1.2, parser (Round 1), diagnostics `MAPLE0502`. **Unknown:** whether the owner had a different spelling in the draft.

## D013 — Event audiences for `emit … to/except` (2026-12-09, M2)

- **Question:** The plan quotes `emit ... to/except` but the draft is absent.
- **Choice:** Minimum audience vocabulary `all | server | client | <entity or query set>`; `except` subtracts. Provisional — listed as owner decision N2 in SPEC §13.
- **Affects:** SPEC §8, M3 feature 10, M4 event buffers. **Unknown:** the draft's actual vocabulary (file missing).

## D014 — Diagnostic codes are provisional (2026-12-09, M2)

- **Question:** The spec needs codes for new errors before the rename (M5) exists.
- **Choice:** Provisional `MAPLE05xx` block in SPEC §15; final numbering confirmed in Round 1 against Mint's catalog layout; M5 owns the prefix decision.
- **Affects:** SPEC §15 only this round. **Unknown:** final codes.

## D015 — Nested git repository at docs/MINT for Mint's git-dependent checks (2026-12-09, M0/M1 follow-up)

- **Question:** After D007, `zed_check.py` `rev` passes but `fetch` still fails: it clones `file://<docs/MINT>` and that path is not a git repository (in Mint's own repo `docs/MINT` *was* the repo root). Also `check_differential` needs `git ls-files` under `docs/MINT` to list the `.mint` files, and with a nested repo present every git command under `docs/MINT` resolves to the nested one.
- **Options:** (a) leave the gate red (unacceptable — R0-01 needs a runnable gate); (b) edit Mint's zed_check (forbidden, rule 5); (c) create a **nested repository** at `docs/MINT` whose `mint-import` branch advertises the grammar commit (fetched from upstream Mint) and whose index holds the imported working tree.
- **Choice:** **(c)** via a new Maple-owned script `scripts/prepare-mint-git.sh` (local + CI). The nested `.git` is gitignored at the repo root and never committed; no file under `docs/MINT` is modified; nested repo size ≈ 6 MB.
- **Evidence:** after running it, `python3 scripts/zed_check.py` → exit 0, `16 Zed checks passed; 4 did NOT run` (SKIPs are passes without `MINT_ZED_REQUIRE_ALL`); outer `git status` stays clean.
- **Affects:** root `.gitignore`, `.github/workflows/ci.yml`, owner check R0-01 pre-step.
- **Unknown:** none material; if the owner dislikes a nested repo, the alternative is dropping the zed checks from the composed gate (would contradict "Mint gate unchanged").

## D016 — RENAME_PLAN proposals are provisional (2026-12-09, M5)

- **Question:** what to call everything after the fork (crates, env vars, config file, diagnostics).
- **Choice:** see `docs/maple/RENAME_PLAN.md` — rules + per-area inventory + execution order. Key provisional picks: `maple-core`/`maple-cli`, `tree-sitter-maple`, `MAPLE####` diagnostics, `MAPLE_*` env vars, `.maple.toml` config, `Maple*` runtime module names (each needs a Roblox-global collision check before applying, O-07). Upstream URLs (`github.com/I3yne/Mint`, grammar `rev`) are explicitly NOT renamed.
- **Affects:** Round 1 rename execution; nothing in Round 0 (no rename executed — read-only rule).
- **Unknown:** collision check for `Maple*` names against the Roblox API dump (deferred to Round 1 step 4).

## D017 — Windows CI watch test treated as a timing flake (2026-12-09, closeout)

- **Question:** `Rust (windows-latest)` job failed on run 48418525468 (head 8f1bf5e): `mint-cli --test strict_luaurc`, `watch_brings_the_file_back_on_the_next_rebuild` panicked at `assertion failed: !luaurc.exists()` (strict_luaurc.rs:212).
- **Evidence:** the test spawns `mint build --watch`, deletes `out/.luaurc`, sleeps 600 ms and asserts no rebuild happened; nothing in this branch touches `crates/**` (git diff vs main is docs/maple, maple/, scripts/, ci.yml only); the same job passed on earlier runs of the same crates (baseline 48403246880 and later runs). Classification: **environment/timing** (watcher debounce vs the fixed 600 ms sleep on a shared runner).
- **Choice:** rerun the failed job once via `gh run rerun --failed`; no test edits (editing a test to pass is forbidden). If the rerun fails again, report it as a persistent red job with this entry as the record — not accepted silently.
- **Affects:** CI record in PROGRESS closeout §6.
- **Unknown:** whether the 600 ms window is marginally flaky on Windows runners in general (Mint's own test; read-only for us).
- **Addendum (2026-12-09, later runs):** the same test failed again on run 48435625849 (head `be01614`) and passed on run 48424311710 (head `3520c0a`) — intermittent, roughly 2 failures in 3 window attempts. The `gh run rerun` API refused attempt-2 reruns ("workflow file may be broken" — spurious; the workflow runs fine). Standing handling: every affected run is reported per job with this entry; no test or workflow edits (read-only Mint; editing a test to pass is forbidden).
