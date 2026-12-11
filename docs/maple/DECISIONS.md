# Maple decisions (never rewritten; numbered D001…)

Format per `AGENT_WORKFLOW.md` §3.2: question, options with evidence, choice, reason, what it affects, what is still unknown. Superseded text gets a dated note pointing at the new entry.

Round 1 (ROUND1_PLAN rule 4): every entry also carries `- **importance:**` and
`- **changes-syntax:**` lines for `scripts/gen-round-summary.sh`. Rubric —
**importance** (to the owner reviewing the round): `high` = shapes what the
owner's code looks like or rejects draft-adjacent syntax; `medium` = semantics,
diagnostics or surface the owner will see; `low` = tooling, infra, internal.
**changes-syntax:** `yes` = defines, changes or rejects code the user writes
(grammar, signatures, keywords, forms); `no` = implementation, runtime
behaviour, tooling or docs only. Both lines are added metadata, not changes to
the decision itself.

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
- **importance:** medium
- **changes-syntax:** no

## D002 — Gate location and composition (2026-12-09, M0)

- **Question:** The plan names the gate `scripts/check-all.sh` "it exists from Mint", but the Mint import lives entirely under `docs/MINT/`, so Mint's gate is `docs/MINT/scripts/check-all.sh` and there is no root `scripts/`.
- **Options:** (a) use Mint's script directly as the Maple gate; (b) create a root `scripts/check-all.sh` that runs Mint's gate as one step and adds Maple's own checks (golden, runtime, mutation self-tests, generated-file freshness) as further steps.
- **Choice:** **(b).** Mint's script stays untouched (rule 5); the root script composes it with Maple checks. The required invocation `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` therefore runs from the repository root and covers everything.
- **Reason:** rule 6 (one gate runs everything) plus rule 5 (Mint untouched).
- **Affects:** `scripts/check-all.sh` (new), CI job `maple`.
- **Still unknown:** whether the Mint sub-gate passes in this sandbox with the bootstrap toolchain (Rust 1.97.0 fallback vs pin 1.99.1). Recorded as a finding if it does not; the closeout reports the real result either way.
- **importance:** medium
- **changes-syntax:** no

## D003 — Tool bootstrap path (2026-12-09, M0)

- **Question:** How to get rustc/cargo, luau-lsp, Lune and Rojo in a sandbox where crates.io, static.rust-lang.org and GitHub release assets are blocked (spike A2).
- **Evidence:** Mint already documents this exact situation: `docs/MINT/scripts/setup-tools.sh` (restricted-egress fallback: Rust 1.97.0 from PyPI wheels via `scripts/bootstrap-offline.py rust`; Git-source vendor tree `bootstrap-offline.py crates` when `MINT_SANDBOX_OFFLINE=1`; luau-lsp built from source by `scripts/build-luau-lsp.py`; Lune/Rojo from a checksum-verified mirror repository).
- **Choice:** run Mint's own `setup-tools.sh` with `MINT_SANDBOX_OFFLINE=1` and `MINT_ALLOW_TOOL_FALLBACK=auto` — i.e. use Mint's documented fallbacks rather than inventing a new path.
- **Reason:** these are Mint's owner-approved sandbox fallbacks (`docs/MINT/README.md:175`, `DECISIONS.md` D003 of Mint); inventing another path would create untracked facts.
- **Affects:** tool versions recorded in spike A5; anything that depends on exact pins is labelled accordingly (e.g. luau-lsp analysis results may be from a source build — recorded per run).
- **Still unknown:** whether the bootstrap completes in the time available (luau-lsp compiles from source).
- **importance:** low
- **changes-syntax:** no

## D004 — Structural mutation inside query loops (2026-12-09, M0 Q12)

- **Question:** The draft pattern `e.remove(Burning)` inside a `for e in query` loop — what does the language promise?
- **Evidence:** spike `maple/spike/q12_iter_safety.luau` + `q15_followups.luau`: removing/deleting/adding on the **current** entity mid-loop is safe in all tested cases (no skips, no double visits, no errors); removing a **different** entity's component mid-loop is **unsafe** (one entity skipped, one visited twice); new matching entities do not join a running loop; jecs defers nothing (operations apply immediately).
- **Choice:** The spec supports mutating/removing the **current** entity inside its own loop; mutating **other** entities' components inside a loop is documented as unsafe with the workaround (collect, apply after the loop). The compiler does not buffer or reorder silently (readable-output rule).
- **Affects:** `SPEC.md` iteration-safety section, `CODEGEN_NOTES.md`, docs warnings. **Unknown:** behaviour of every other structural op combination (logged in BACKLOG).
- **importance:** medium
- **changes-syntax:** no

## D005 — Priority-based RunService APIs are not `schedule` targets (2026-12-09, M0 Q15b)

- **Question:** Should `schedule` map to `BindToRenderStep` / `BindToSimulation` / `BindToAnimation` (the priority/frequency callbacks)?
- **Evidence:** official RunService page (fetched 2026-12-09): these take integer priorities with engine-defined tie-breaking ("randomly pick one to run first" for BindToRenderStep) and fixed frequencies.
- **Choice:** **No.** `schedule` names events only. Priorities would contradict O-05 (no promised order inside a phase) and add a second ordering system; fixed-frequency stepping is covered by Maple's fixed-timestep feature instead.
- **Affects:** SPEC `schedule` grammar/semantics. **Unknown:** whether users will later want frequency-limited handlers → BACKLOG.
- **importance:** low
- **changes-syntax:** no

## D006 — `Rollback` is a usable `schedule` target, `Misprediction` and `RobloxGuiFocusedChanged` are not (2026-12-09, M0 Q15c)

- **Question:** Mint permanently gates all three (`data/events.json` `gated` list); the owner requires `schedule` to cover every **usable** RunService event.
- **Evidence:** Mint's Studio verification 2026-11-05 (0.745) in `docs/MINT/docs/roblox-runservice-events.md`: `Misprediction` **cannot connect** from game code (capability `PluginOrOpenCloud`) → unusable; `RobloxGuiFocusedChanged` is `RobloxScriptSecurity` → unusable; `Rollback` **connects on both sides** but was never observed firing. Official page fetched 2026-12-09 confirms `Rollback` exists with `Security: None` and `time: double`.
- **Choice:** `schedule` may name **8 events**: the 7 Mint exposes + `Rollback` (sides: both, per Studio connect test; caveat documented: no observed producer, handler may never fire). Naming `Misprediction` or `RobloxGuiFocusedChanged` is a compile-time diagnostic. This **supersedes Mint's gating for Maple** (Mint's own behaviour is untouched — it is a Maple decision about Maple's surface).
- **Affects:** SPEC `schedule` coverage table, M4 scheduler event table, M3 golden feature 6 (one schedule per usable event).
- **Unknown / owner review:** whether the owner wants `Rollback` excluded like Mint did (it is listed in the SPEC "Needs owner decision" if so — provisionally included).
- **importance:** medium
- **changes-syntax:** yes

## D007 — Git-history-dependent Mint checks: prefetch instead of edit or drop (2026-12-09, M0 A4/CI)

- **Question:** The import squashed Mint's history into one commit, so Mint's own `zed_check.py` `check_rev` (and the `Zed extension` CI job's "Grammar, queries and manifest" step) fail with `rev <hash> is not a commit of this repository`. Mint's files must not be edited (rule 5); the plan allows minimal workflow changes for repository-settings failures (rule 8).
- **Evidence:** CI run 48403246880 annotations (Zed extension job): `git fetch --depth 1 origin 8c1e258f4717be96ec121c0d10c6ecac8ce6d758 failed … not a commit of this repository`. Local check: `git fetch --depth 1 https://github.com/I3yne/Mint 8c1e258…` succeeds and `git cat-file -e` then passes (run above).
- **Choice:** Before checks that need it, **prefetch the grammar commit from the upstream Mint repository** (`git fetch --depth 1 https://github.com/I3yne/Mint <rev-from-zed/extension.toml>`) — in the adapted CI jobs (maple + zed) and documented for the local gate. Additionally the Maple-gate CI job runs `docs/MINT/scripts/setup-zed-tools.sh` because `zed_check.py` exits 2 without the Python tree-sitter binding (its own documented contract).
- **Reason:** no Mint file changes, no job dropped, and the check keeps its real meaning (the grammar tree in this repo must match the commit Zed builds).
- **Affects:** `.github/workflows/ci.yml`, `docs/maple/OWNER_CHECKS.md` (local pre-step), gate runs.
- **Unknown:** whether every other `zed_check` check passes in this layout (observed in A6).
- **importance:** low
- **changes-syntax:** no

## D008 — Struct/entity name matching and annotation checks (2026-12-09, M2, O-01)

- **Question:** How does `entity slime { … }` find its struct, and does `local e: Slime = entity { … }` check anything?
- **Choice:** Name match **ignoring the case of the first letter** (`slime` ↔ `Slime`), per the supervising chat's reading the owner told us to log. Anonymous `entity { … }` has no struct check. **`local e: Slime = entity { … }` performs an explicit check** (annotation names a struct; provided components must fit the struct's fields; extra components are allowed).
- **Reason:** O-01 fixes by-name matching and leaves the annotation case to us; an annotation that silently means nothing would be a trap.
- **Affects:** SPEC §2.5, diagnostic `MAPLE0503`, M3 golden feature 3. **Unknown:** whether the owner wants first-letter-only case folding vs full case-insensitivity.
- **importance:** high
- **changes-syntax:** yes

## D009 — Reproducible order inside a phase (2026-12-09, M2, O-05)

- **Question:** O-05 forbids promising an order inside a phase but requires the implementation to behave the same on every run.
- **Choice:** Sort handlers by `(file path lexicographic, line ascending)`; systems by their declaration site. Documented as an implementation detail with an explicit "do not rely on it" note.
- **Reason:** stable, cheap, no hidden state; matches "user who needs order declares another phase".
- **Affects:** SPEC §7.2/§7.5, M4 scheduler sort, docs. **Unknown:** nothing material.
- **importance:** low
- **changes-syntax:** no

## D010 — Built-in instance component name = `InstanceRef` (2026-12-09, M2, O-07)

- **Question:** O-07 leaves the built-in component name open (`Ref`, `InstanceRef`, …) and requires checking collisions with Roblox globals and the "component name = type name" rule.
- **Evidence:** `Ref` is a plausible user type name; `Instance` collides with the Roblox global `Instance`; jecs exports checked (B1/Q-list export table `jecs.luau:8229-8290`) — `InstanceRef` collides with none.
- **Choice:** **`InstanceRef`** (also the supervising recommendation).
- **Affects:** SPEC §10, M3 feature 12, M4 binding module. **Unknown:** none.
- **importance:** low
- **changes-syntax:** yes

## D011 — Optional query terms are implemented with `get`, not a jecs modifier (2026-12-09, M2, Q4)

- **Question:** The grammar has `?T` (O-04 lists `?` as a prefix) but jecs has no optional term (Q4 run).
- **Choice:** Generate the loop over the required terms only and bind `?T` as `world:get(e, T)` (nil when absent). Read-only stays compile-time only (Q4: no jecs read-only).
- **Reason:** correct on stock jecs, readable output, no runtime hacks.
- **Affects:** SPEC §4.3, CODEGEN_NOTES (M3). **Unknown:** performance of `get` in hot loops (BACKLOG: measure).
- **importance:** medium
- **changes-syntax:** no

## D012 — Side declaration is a file attribute (2026-12-09, M2)

- **Question:** The plan requires side-sensitive diagnostics but the draft (absent) defined no side spelling.
- **Choice:** `@server` / `@client` own-line or inline file attribute; neither = shared. `@world`/`@schedule` files may carry it too.
- **Reason:** follows Mint's side model (shared/server/client, `data/sides.json`) with the least new syntax.
- **Affects:** SPEC §1.2, parser (Round 1), diagnostics `MAPLE0502`. **Unknown:** whether the owner had a different spelling in the draft.
- **importance:** high
- **changes-syntax:** yes

## D013 — Event audiences for `emit … to/except` (2026-12-09, M2)

- **Question:** The plan quotes `emit ... to/except` but the draft is absent.
- **Choice:** Minimum audience vocabulary `all | server | client | <entity or query set>`; `except` subtracts. Provisional — listed as owner decision N2 in SPEC §13.
- **Affects:** SPEC §8, M3 feature 10, M4 event buffers. **Unknown:** the draft's actual vocabulary (file missing).
- **importance:** medium
- **changes-syntax:** yes

## D014 — Diagnostic codes are provisional (2026-12-09, M2)

- **Question:** The spec needs codes for new errors before the rename (M5) exists.
- **Choice:** Provisional `MAPLE05xx` block in SPEC §15; final numbering confirmed in Round 1 against Mint's catalog layout; M5 owns the prefix decision.
- **Affects:** SPEC §15 only this round. **Unknown:** final codes.
- **importance:** low
- **changes-syntax:** no

## D015 — Nested git repository at docs/MINT for Mint's git-dependent checks (2026-12-09, M0/M1 follow-up)

- **Question:** After D007, `zed_check.py` `rev` passes but `fetch` still fails: it clones `file://<docs/MINT>` and that path is not a git repository (in Mint's own repo `docs/MINT` *was* the repo root). Also `check_differential` needs `git ls-files` under `docs/MINT` to list the `.mint` files, and with a nested repo present every git command under `docs/MINT` resolves to the nested one.
- **Options:** (a) leave the gate red (unacceptable — R0-01 needs a runnable gate); (b) edit Mint's zed_check (forbidden, rule 5); (c) create a **nested repository** at `docs/MINT` whose `mint-import` branch advertises the grammar commit (fetched from upstream Mint) and whose index holds the imported working tree.
- **Choice:** **(c)** via a new Maple-owned script `scripts/prepare-mint-git.sh` (local + CI). The nested `.git` is gitignored at the repo root and never committed; no file under `docs/MINT` is modified; nested repo size ≈ 6 MB.
- **Superseded by D032 (Round 0b):** the cause was removed instead — the script and the nested repo are deleted.
- **Evidence:** after running it, `python3 scripts/zed_check.py` → exit 0, `16 Zed checks passed; 4 did NOT run` (SKIPs are passes without `MINT_ZED_REQUIRE_ALL`); outer `git status` stays clean.
- **Affects:** root `.gitignore`, `.github/workflows/ci.yml`, owner check R0-01 pre-step.
- **Unknown:** none material; if the owner dislikes a nested repo, the alternative is dropping the zed checks from the composed gate (would contradict "Mint gate unchanged").
- **importance:** low
- **changes-syntax:** no

## D016 — RENAME_PLAN proposals are provisional (2026-12-09, M5)

- **Question:** what to call everything after the fork (crates, env vars, config file, diagnostics).
- **Choice:** see `docs/maple/RENAME_PLAN.md` — rules + per-area inventory + execution order. Key provisional picks: `maple-core`/`maple-cli`, `tree-sitter-maple`, `MAPLE####` diagnostics, `MAPLE_*` env vars, `.maple.toml` config, `Maple*` runtime module names (each needs a Roblox-global collision check before applying, O-07). Upstream URLs (`github.com/I3yne/Mint`, grammar `rev`) are explicitly NOT renamed.
- **Affects:** Round 1 rename execution; nothing in Round 0 (no rename executed — read-only rule).
- **Unknown:** collision check for `Maple*` names against the Roblox API dump (deferred to Round 1 step 4).
- **importance:** medium
- **changes-syntax:** yes

## D017 — Windows CI watch test treated as a timing flake (2026-12-09, closeout)

- **Question:** `Rust (windows-latest)` job failed on run 48418525468 (head 8f1bf5e): `mint-cli --test strict_luaurc`, `watch_brings_the_file_back_on_the_next_rebuild` panicked at `assertion failed: !luaurc.exists()` (strict_luaurc.rs:212).
- **Evidence:** the test spawns `mint build --watch`, deletes `out/.luaurc`, sleeps 600 ms and asserts no rebuild happened; nothing in this branch touches `crates/**` (git diff vs main is docs/maple, maple/, scripts/, ci.yml only); the same job passed on earlier runs of the same crates (baseline 48403246880 and later runs). Classification: **environment/timing** (watcher debounce vs the fixed 600 ms sleep on a shared runner).
- **Choice:** rerun the failed job once via `gh run rerun --failed`; no test edits (editing a test to pass is forbidden). If the rerun fails again, report it as a persistent red job with this entry as the record — not accepted silently.
- **Affects:** CI record in PROGRESS closeout §6.
- **Unknown:** whether the 600 ms window is marginally flaky on Windows runners in general (Mint's own test; read-only for us).
- **Addendum (2026-12-09, later runs):** the same test failed again on run 48435625849 (head `be01614`) and passed on run 48424311710 (head `3520c0a`) — intermittent, roughly 2 failures in 3 window attempts. The `gh run rerun` API refused attempt-2 reruns ("workflow file may be broken" — spurious; the workflow runs fine). Standing handling: every affected run is reported per job with this entry; no test or workflow edits (read-only Mint; editing a test to pass is forbidden).
- **importance:** low
- **changes-syntax:** no

## D018 — SPEC re-based on the real draft (2026-12-10, B2)

- **What:** `docs/maple/SPEC.md` is rewritten on `SPEC_DRAFT_v2.md` (the owner's syntax source, F-02). The Round 0 reconstruction (v1) is superseded and survives only in git history; `SPEC_REBASE.md` records every construct's v1 treatment and resolution.
- **Why:** F-01 — the draft was absent during Round 0, so v1 was built from plan+inputs alone and diverged on block style, struct meaning, query markers, schedule form, hooks, audiences, `@linked`/`@collection` shapes (ROUND0B_PLAN §1).
- **Alternatives:** keep v1 (rejected: O-14 says v1's `[designed here]` constructs are not accepted as written); merge v1 and draft line by line without a table (rejected: no audit trail — hence SPEC_REBASE.md first, per plan B1).
- **How to overrule:** amend the draft (owner-only, → v3 with changelog) and re-run the rebase rows that cite it.
- **Affects:** SPEC.md (full rewrite), SPEC_REBASE.md, all golden inputs (B3), diagnostics numbering.
- **importance:** high
- **changes-syntax:** yes

## D019 — `Main.resource` on an already-existing resource (2026-12-10, B2)

- **What:** creating a resource that already exists is a **programming error**: debug build asserts with a clear message; release build is a no-op (keeps the old value).
- **Why:** draft §2.2 is silent; v1 had exactly this behaviour `[designed here]` and nothing contradicts it (Q11: resources are `set(Comp, Comp, v)` on the component entity). Failing loud in debug catches double-init; release must not crash a running game.
- **Alternatives:** (b) last-write-wins (hides bugs); (c) error in release too (punishes shipping builds); (d) return a status (noisy API).
- **How to overrule:** say "resource re-create = last write wins" (or any other rule) and SPEC §2 changes in one edit.
- **Affects:** SPEC §2.2; ROUND0_SPIKE Q11 pointer now resolves here.
- **importance:** medium
- **changes-syntax:** no

## D020 — Round 1 meaning of `in <World>` and world-qualified queries (2026-12-10, B2)

- **What:** `in <World>` (entity statements) and world-qualified queries/calls (`Lobby query {…}`, `Lobby.set(…)`) **compile only when the name is the default world** (a no-op qualification); any other world name is compile error `MAPLE0509 multi-world deferred`. The syntax stays exactly as the draft writes it (inputs §5: keep syntax free for later rounds).
- **Why:** Round 1 implements one world (inputs §5); silently accepting `in Lobby` and ignoring it would lie; a hard error keeps the deferred feature honest and the diagnostic points at §3.
- **Alternatives:** (b) accept and ignore any world name (dishonest); (c) drop the syntax now (breaks inputs §5).
- **How to overrule:** owner accepts "accept-and-ignore" or accelerates multi-world; one SPEC §3/§11 edit.
- **Affects:** SPEC §11 (multi-world), diagnostics MAPLE0509, golden inputs must not use non-default worlds in Round-1-passing code.
- **importance:** high
- **changes-syntax:** yes

## D021 — `on change` drops the `old` parameter (2026-12-10, B2)

- **What:** signature is `on change Health(e, new)` — two parameters. A third parameter is compile error `MAPLE0512`.
- **Why:** spike Q5 — jecs hooks deliver the new value only; the draft itself flags `old` as undecidable (§7.1). Storing the previous value would mean wrapping **every** `set` with a read-before-write, adding cost to the hottest path and contradicting the zero-overhead rule (draft §1).
- **Alternatives:** (b) Maple keeps an old-value slot per component+entity (memory + write cost, breaks zero-overhead); (c) accept `(e, old, new)` with `old = nil` (silently lies to the user).
- **How to overrule:** owner accepts the storage cost → SPEC §8 changes and the codegen stores old values.
- **Affects:** SPEC §8.1 (changes the draft's example — listed in the B2 example checklist), diagnostics MAPLE0512, golden `12-signal`-style hooks in B3.
- **importance:** high
- **changes-syntax:** yes

## D022 — Coverage of `on construct Entity(e)` / `on destroy Entity(e)` (2026-12-10, B2)

- **What:** `construct` fires for entities created by compiled Maple `entity {…}` statements (codegen calls a runtime helper immediately after the spawn). `destroy` fires immediately before an **explicit** despawn — `e.despawn()` / `Main.despawn(e)` — for any entity. Neither fires for: entities created by hand-written Luau (`world:entity()`), cascade deletions (e.g. `ChildOf` children deleted with a parent, jecs cleanup policies), or `world:delete` called directly.
- **Why:** jecs has no entity-lifecycle hooks (Q9: no public observer; Q5: component hooks only). The honest scope is "where the compiler emits the call". The draft asks the agent to define the limit from what jecs offers — this is that limit.
- **Alternatives:** (b) build a global construct hook on the observer (Q9 machinery: expensive, fires for every entity of every watched archetype — rejected for Round 1); (c) drop the hooks (draft lists them; O-14e keeps them).
- **How to overrule:** owner asks for observer-based global coverage → moves to a later round with a cost note.
- **Affects:** SPEC §8.1, CODEGEN_NOTES, golden hooks feature (B3).
- **importance:** medium
- **changes-syntax:** no

## D023 — In-place mutation warning (2026-12-10, B2)

- **What:** keep v1's `MAPLE0510` as a **warning**: a table-field assignment (`pos.x += 1`) to a binding that came from a query term of a component that has an `on change` hook for it (syntactic best effort) warns that the hook will not fire.
- **Why:** Q5 fact; the draft asks the agent to decide the warning detail; a warning (not error) matches "detectable cases only" and never blocks valid code that intentionally skips the hook.
- **Alternatives:** (b) error (too aggressive — in-place writes are legitimate when no reaction is needed); (c) no warning (users get silently dead hooks).
- **How to overrule:** "make it an error" or "drop it" — one diagnostics-table edit.
- **Affects:** SPEC §3/§8 diagnostics.
- **importance:** medium
- **changes-syntax:** no

## D024 — `signal` borrows Mint's runtime; keyword lands in Round 1 (2026-12-10, B2)

- **What:** the draft's §7.4 "borrow Mint's signal" means: Maple's `signal` declarations compile to Mint's `runtime/Signal.luau` (+ its vendored SignalPlus), copied into `maple/runtime/` when the keyword is implemented (Round 1). Round 0b only specifies the surface: `signal Name(params)` at top level; `Name:Fire(...)` immediate, `Name:Connect(fn)` returns a connection (Mint's shape — to be confirmed against Mint's source when implemented).
- **Why:** draft says borrow directly; I-06 keeps `vendor/signalplus` only if used — this decision is what uses it (SignalPlus is Signal's dependency, Mint README versions Trove 1.8.0 / SignalPlus 3.7.2).
- **Alternatives:** (b) drop `signal`, use only `on change`/`observe` (loses the immediate-callback case the draft keeps open); (c) write a new signal (pointless when Mint's is proven).
- **How to overrule:** "no signal keyword in Round 1" → moves to BACKLOG; vendors then stay unused and may be removed (I-06).
- **Affects:** SPEC §8.4, BACKLOG (implementation timing), vendor retention.
- **importance:** high
- **changes-syntax:** yes

## D025 — Sides of the `@world` and `@schedule` files (2026-12-10, B2)

- **What:** both files are inherently `@shared`: they must **not** carry a side marker (`MAPLE0508` if they do). Side rules are enforced where the draft puts them — on **handler files**: a handler in an `@server` file may only bind phases whose `schedule <Event>` event exists on the server (client-only events ⇒ `MAPLE0502`). File side marker rules (mirroring Mint): the marker (`@server`/`@client`/`@shared`) is the first non-comment, non-blank line after `--!strict`-style directives; at most one (`MAPLE0505`); no marker means `@shared` (draft §1; Mint's configurable `defaultSide` is **not** adopted — draft fixes the default).
- **Why:** the project has one world (must exist on both sides) and one schedule (must name client-only events for the client build while handlers live in side-marked files — draft §6.2's rule is per handler file: "phase ผูกกับ event ที่ไม่มีในฝั่งของไฟล์นั้น"). Mint puts the marker above `className` (LANGUAGE.md:9-11); the file-level analog is the top of the file.
- **Alternatives:** (b) side-markable schedule file that only runs on one side (breaks one-project-schedule); (c) allow the marker anywhere (drags Mint's class-level placement onto files badly).
- **How to overrule:** owner wants a side-restricted schedule → SPEC §1/§7 edit.
- **Affects:** SPEC §1.1/§7, diagnostics MAPLE0505/0508.
- **importance:** high
- **changes-syntax:** yes

## D026 — No `Shutdown` phase in Round 1 (2026-12-10, B2)

- **What:** the draft (§9) leaves it to the agent whether to add Mint's server `Shutdown` phase (bound to `BindToClose`). **Not added.** `PreStartup/Startup/PostStartup/Ready` stay the complete built-in set.
- **Why:** O-05 (owner) says "The only names Maple itself provides are the startup hooks the draft lists (PreStartup, Startup, PostStartup, Ready)" — owner decisions beat the draft's open question. Adding a fifth name would contradict O-05.
- **Alternatives:** add it anyway (rejected: precedence); silently ignore the question (rejected: docs must stay true).
- **How to overrule:** owner amends O-05 ("plus Shutdown") → one SPEC §7 edit + scheduler hook to `BindToClose`.
- **Affects:** SPEC §7; BACKLOG entry (so the idea is not lost).
- **importance:** medium
- **changes-syntax:** yes

## D027 — `service` list separators (2026-12-10, B2)

- **What:** both forms parse: `service Players ReplicatedStorage` (draft §8.3, whitespace-separated) and `service Players, RunService` / `service { Players, RunService, }` (Mint's documented forms, LANGUAGE.md:7).
- **Why:** draft is the syntax source (its example has no commas) but Mint's parser accepts commas and Maple mirrors Mint's service surface (draft §8.3 "รูปแบบเดียวกับ Mint"); accepting both costs nothing and lets Mint examples be copied.
- **Alternatives:** draft-only (rejects Mint-style lines); Mint-only (rejects the draft's own example).
- **How to overrule:** pick one separator style — grammar edit in SPEC §17.
- **Affects:** SPEC grammar sketch §17, golden services example if any.
- **importance:** medium
- **changes-syntax:** yes

## D028 — Startup file-list entries are unique file stems (2026-12-10, B2)

- **What:** entries in `PreStartup { … }` (and the other startup phases' blocks) are bare file **stems** (filename without `.mple`), as the draft's `file_name` example shows. Two project files sharing a stem, when both are listed, is compile error `MAPLE0513` (ambiguous entry).
- **Why:** the draft shows identifiers, not paths; stems match how a project is usually laid out (one folder of `.mple` files) and the error keeps ambiguity out instead of guessing.
- **Alternatives:** (b) full relative paths as quoted strings (deviates from the draft's bare-name example); (c) allow duplicates silently (first match wins — hides mistakes).
- **How to overrule:** "use paths" → one grammar + SPEC §7 edit.
- **Affects:** SPEC §7, diagnostics MAPLE0513.
- **importance:** medium
- **changes-syntax:** yes

## D029 — Golden input/expected file conventions (B3)

- **What:** Two format conventions for the goldens: (1) an `input.mple` may
  contain more than one draft file, separated by `-- ==== FILE: <name>
  (kind) ====` headers, so one evidence file can show the `@schedule`/
  `@world` file next to an ordinary code file (the plan asks for a single
  `input.mple` per directory); (2) each `expected.luau` packs its prelude so
  every emission lands on the source's line (comments live after
  `return Gen`), because O-12 line correspondence is checked by
  `Harness.checkLines`.
- **Why:** The draft's schedule/world files contain nothing but their own
  statements, so handlers cannot live in them — evidence needs both files;
  and the line check only passes if generated glue never consumes a line
  inside a handler block.
- **Alternatives:** separate `input` files per directory (breaks the plan's
  one-`input.mple` shape); weakening the check to body-only for hooks too
  (would leave `world:added`/`Observer.new` positions unchecked).
- **How to overrule:** change GOLDEN_COVERAGE/CODEGEN_NOTES and re-pack the
  goldens.
- **importance:** low
- **changes-syntax:** no

## D030 — Observer `excluded` option and the stale-`has` fact (B3c)

- **What:** `maple/runtime/observer.luau` gained `options.excluded` (draft
  `observe … { A, !B }`, O-14a), and re-matches triggered from an excluded
  term's removal **ignore the term being removed** (`matchesTerms(..., ignore)`),
  skipping `delete` callbacks.
- **Why (run evidence, Q17):** inside a `world:removed` callback
  `world:has(e, C)` still returns true (probe output recorded in
  ROUND0_SPIKE "hook visibility probe"), so a naive re-match never fires the
  enter; `added` callbacks already see the component.
- **Alternatives:** defer re-matches with `task.defer` (extra scheduling,
  harder to test under Lune); drop `!Dead` support from observe (the draft's
  own example uses it).
- **How to overrule:** change the observer and golden 19 together.
- **Mint files touched:** none.
- **importance:** medium
- **changes-syntax:** no

## D031 — Lifecycle emission shape, despawn rewrite, two observers (B3c)

- **What:** (a) `on construct/destroy Entity` compile to **module-local
  listener tables** inside the generated build — construct fires after the
  compiled `entity { … }` body is composed, destroy immediately before the
  explicit despawn; (b) `e.despawn()` / `Main.despawn(e)` rewrite to
  `world:delete(e)` (jecs 1.0.15 has no `despawn` — run); (c) two `observe`
  statements compile to **two** runtime observers (no merging in Round 0).
- **Why:** jecs has no lifecycle signal (D022 scope pins which events exist);
  `world:delete` is the real API (verified by the golden tests); merging
  observers would hide the source's two statements behind one membership set
  with no test demanding it.
- **Alternatives:** a `runtime/lifecycle.luau` module now (deferred to Round 1
  in BACKLOG); name the rewrite `despawn` in output (lies about the API);
  merge observers (optimisation, listed in CODEGEN_NOTES).
- **How to overrule:** change golden 18/19 + CODEGEN_NOTES sections.
- **importance:** medium
- **changes-syntax:** no

## D032 — Mint-git cause removed: zed_check patched, prepare-mint-git.sh deleted (B6)

- **What:** `docs/MINT/scripts/zed_check.py` now works without a nested
  `.git` at `docs/MINT`: the `rev` check resolves the pinned grammar commit
  through the working tree when it is a real Mint clone, otherwise through a
  bare cache at `docs/MINT/tools/zed-mint.git` (git-ignored) fetched depth-1
  from `https://github.com/I3yne/Mint`; the `fetch` check uses
  `ROOT.as_uri()` when `docs/MINT/.git` exists and `REPOSITORY_URL` otherwise
  (the same remote Zed itself uses). `scripts/prepare-mint-git.sh` is
  deleted, its two CI steps removed, references updated; the `.gitignore`
  line stays as belt-and-braces.
- **Why:** I-11 allows editing Mint; the plan says prefer removing the cause.
  The nested repo was the thing that needed a manual first step, GNU-only
  `grep -oP`, a network fetch, and a proof that it does not disturb the root
  repository — all five problems disappear with it.
- **Evidence:** without any nested `.git`, `python3 scripts/zed_check.py` →
  exit 0, 16 ok / 4 SKIP / 0 FAIL (compiler-dependent skips as before);
  `git status --porcelain` at the root shows only this round's edits.
- **Network/offline:** one depth-1 fetch from github.com on a cold cache
  (warm cache: `docs/MINT/tools/zed-mint.git` persists across runs);
  offline with a cold cache the `rev` check fails with the fetch error.
- **Alternatives (rejected):** keep `prepare-mint-git.sh` and make it
  idempotent/portable (still a nested `.git` inside the tracked tree);
  point `origin` at the root Maple repo (wrong history).
- **Mint files touched:** `docs/MINT/scripts/zed_check.py` (reason: cause
  removal per B6/I-11).
- **How to overrule:** restore the script from git history (commit before
  `815c945`-era files; the script's last version is in Round 0 history) and
  revert the zed_check hunks.
- **importance:** low
- **changes-syntax:** no

## D033 — Windows flake: quiescence wait added to the watch test (B6e, D017 follow-up)

- **What:** `docs/MINT/crates/mint-cli/tests/strict_luaurc.rs`
  (`watch_brings_the_file_back_on_the_next_rebuild`) now waits for the
  initial build to go **quiescent** (output content stable across two reads
  250 ms apart) before deleting `out/.luaurc`, instead of deleting as soon as
  the file first exists.
- **Why:** the recorded flake (D017: 2 fails / 6 Windows runs) fits an
  in-flight first rebuild rewriting `.luaurc` inside the 600 ms
  "nothing rebuilds" window; deleting after quiescence closes that race.
  Cheap (~8 lines), keeps the test's intent.
- **Honesty:** this machine cannot run Windows; the fix is logically targeted
  but the proof is the next Windows CI runs — the BACKLOG entry stays until
  several green Windows runs are recorded.
- **Alternatives:** delete the test (loses the watch invariant); leave as-is
  (accepted red was never an option — accepted red: none).
- **Mint files touched:** `docs/MINT/crates/mint-cli/tests/strict_luaurc.rs`
  (reason: D017 flake, B6(e) explicitly allows it).
- **How to overrule:** revert the hunk; the flake returns to BACKLOG as
  unfixed.
- **importance:** low
- **changes-syntax:** no

## D034 — O-18 implementation: same-name Maple tag, untag removes it, `Destroying` despawns (2026-12-09, R1-M0(c))

- **What:** three linked rules implementing owner decision O-18:
  (1) `@collection tag X` — the identifier is also the Maple tag component
  (set on the entity when the Roblox tag is gained, removed when it is lost);
  (2) a genuine untag removes that component and the entity **survives**
  (keeping `InstanceRef`; re-tag reuses the same entity per O-07);
  (3) the entity is **despawned only when the Instance is destroyed**, detected
  by connecting `Instance.Destroying` once per bound instance — the
  `GetInstanceRemovedSignal` callback checks `inst:IsDescendantOf(game)` and
  removes the component only when the instance is still in the DataModel, so a
  plain unparent changes nothing. Either callback order is tolerated.
- **Why:** O-18 requires tag-removal ≠ despawn and asks the agent to decide and
  log the destroy detection. Official docs (fetched 2026-12-09) say
  `GetInstanceRemovedSignal` fires on `RemoveTag` **and** on DataModel exit
  (C27), so that signal alone cannot tell the two apart; `Instance.Destroying`
  exists in the API dump (`globalTypes.d.luau:9451`, C28) and is the
  docs-recommended destroy detector. The same-name component makes "symmetric
  with add" concrete (add gives the entity the tag; untag takes it back).
- **Evidence:** red-first — the new binding tests failed 5 ways on the old
  code (untag despawned), then passed 12/12 after the change; goldens 05/06
  extended (re-tag reuses the entity; unparent keeps it; destroy despawns).
- **Alternatives:** (b) removed signal always despawns (the old policy —
  directly contradicts O-18); (c) `Parent == nil` as the destroy test (a plain
  unparent looks identical); (d) a `destroyed` flag set by `Destroying` and
  read in the removed callback (order-sensitive under deferred SignalBehavior).
- **How to overrule:** change SPEC §8.2, `maple/runtime/binding.luau` and
  goldens 05/06 together (one edit each).
- **Affects:** SPEC §8.2, claims C27/C28, `maple/runtime/binding.luau`,
  `maple/codegen/golden_harness.luau` (fake instances gain `Destroying` +
  `IsDescendantOf`), goldens 05/06, CODEGEN_NOTES/GOLDEN_COVERAGE rows.
- **Still unknown:** real-Studio ordering of `Destroying` vs the removed signal
  under deferred `SignalBehavior` (design is order-independent); whether
  re-entering the DataModel re-fires `GetInstanceAddedSignal` (not needed for
  correctness — the tag component was never removed on exit).
- **importance:** medium
- **changes-syntax:** no

## D035 — Query loop binding rule (O-21, run-verified against vendored jecs) (2026-12-09, R1-M0(c))

- **What:** the loop-variable rule written into SPEC §4.4: after `e`, one
  variable per data-carrying term in written order — required/read-only value
  components from the iteration slot; optional terms from a separate
  `world:get` (D011, not in the query); a wildcard pair binds the pair's
  **value** when the relation is declared valued and otherwise the **target**
  via `world:target(e, Rel)`. Tags, given-target pairs and `with`/`without`
  bind nothing; because every query term still occupies a positional slot,
  codegen pads unbound terms with `_`.
- **Why (runs, 2026-12-09):** `maple/spike/r1_o21_bindings.luau` proved the
  slot layout (`query(Velocity, pair(ChildOf,w), Position)` yields
  `vel, nil, pos` — positional nils, C10), that tags/given pairs yield `nil`
  (C6/C7), valued pairs yield their value whether wildcard or given (C9/C13),
  and `world:target(e, ChildOf)` returns the target (C14). `r1_o21_hooks_probe`
  showed `world:add` is idempotent while repeated `world:set` re-fires
  `changed` — hence tag components use `add`. O-21's proposal was verified
  and **corrected in two places**: a wildcard pair never yields the target
  from iteration (it yields the value or `nil` — the target comes from
  `world:target`), and a *valued* given-target pair does yield its value.
- **Alternatives:** bind `nil` slots as real variables (dead bindings, lies);
  always bind the wildcard target (breaks golden 21, which binds the value);
  drop the SPEC §5 `Targeting(_)` example (loses the draft's own usage).
- **How to overrule:** edit SPEC §4.4 + the gate test together.
- **Affects:** SPEC §4.4/§5, claims C29, `maple/codegen/query-bindings.test.luau`
  (new, in the gate), `maple/runtime/binding.luau` (tag components use `add`),
  CODEGEN_NOTES (padding), BACKLOG (valued-wildcard target limit).
- **Still unknown:** whether Studio behaves identically (jecs is the same
  vendored code — expected, not run there); performance of `world:target` in
  hot loops (unmeasured).
- **importance:** high
- **changes-syntax:** no

## D036 — Golden 16 gains the keyword term forms; §16 grammar gains keyword prefixes (2026-12-09, R1-M0(e))

- **What:** golden `16-query-ops` now exercises `read`, `const`, `without`,
  `with` and `?` (the draft §4.2 keyword/alias forms) in two extra loops, and
  SPEC §16's `Term` rule gains `PrefKw = "read" | "const" | "without" | "with"`
  as contextual keywords that exist only inside a query body.
- **Why:** the plan's M0(e) found the golden's header promising read-only and
  keyword forms the input never used; the draft's §4.2 table lists the
  keywords, so the grammar sketch must accept them (M2 parses exactly §16).
  Adding real loops is stronger evidence than fixing the header alone.
- **Alternatives:** fix the header only (leaves the forms unpinned until M2/M3
  tests); a new golden (more files for the same coverage).
- **How to overrule:** revert the golden to the six-term header-only version
  and drop `PrefKw` from §16.
- **Affects:** `maple/golden/16-query-ops/{input,expected,test}`, SPEC §16.
- **importance:** low
- **changes-syntax:** no

## D037 — M1 workspace: incremental copy strategy, offline vendor reuse, no toolchain pin (2026-12-09, R1-M1)

- **What:** three linked M1 choices: (1) the crates are filled **milestone by
  milestone** — M1 lands the workspace shell (`maple-core` lib constant,
  `maple-cli` binary `maple` with `--version`/`--help`) and each later
  milestone copies the Mint `keep`/`adapt` modules it needs, renamed as they
  come in; (2) offline builds reuse **Mint's vendor tree** through a
  git-ignored root `.cargo/config.toml` that the gate creates when
  `docs/MINT/.cargo/vendor` exists (CI has network and never creates it);
  (3) **no root `rust-toolchain.toml`** — the sandbox has plain cargo 1.97.0
  (no rustup, so a pin would be ignored locally and only affect CI); the pin
  can be added when CI shows it matters.
- **Why:** a literal "copy every keep/adapt file at M1" does not compile:
  `build/mod.rs` orchestrates `emit_classes` etc. which the audit classifies
  `remove later` (OOP), so the copy has to be surgical and incremental or it
  drags the OOP core in. Spike evidence (M1): a temp crate with serde +
  serde_json **built and ran offline** from `docs/MINT/.cargo/vendor`
  (`cargo build --offline` EXIT=0, output `{"x":1}`) — the vendor approach is
  proven before any dependency is added. The Maple gate needs cargo anyway
  (R1-M1 acceptance), so it also owns the local vendor-config convenience.
- **Alternatives:** copy-all-now (does not compile without the OOP files —
  rejected with evidence above); a root vendor tree of its own (duplicates
  52 crates for nothing); committing `.cargo/config.toml` (would break CI,
  which has no vendor tree); a root rust-toolchain pin (no rustup locally to
  honour it; CI runners already provide a toolchain through setup-tools).
- **How to overrule:** "copy everything up front" → one restructure of
  `crates/`; "pin the toolchain" → add `rust-toolchain.toml` + CI install
  step.
- **Affects:** root `Cargo.toml`, `crates/maple-{core,cli}/**`,
  `.gitignore` (`/.cargo/`, `/target/`), `scripts/check-all.sh` (cargo
  section + config bootstrap), `scripts/selftest-cargo-gate.sh`, `Cargo.lock`.
- **Still unknown:** whether CI's setup-tools leaves a vendor tree (if it
  does, the gate's config makes CI offline too — harmless because the vendor
  is complete for Mint's lock; if a future Maple dep is not vendored, the
  gate fails loudly and we extend the vendor or drop `--offline`).
- **importance:** medium
- **changes-syntax:** no

## D038 — Maple's diagnostic code blocks and the seeded catalog (2026-12-09, R1-M2)

- **What:** Maple's code space is `MAPLE####` (O-13) with two blocks live
  from day one: **`MAPLE01xx` syntax** — `MAPLE0004` nesting/length guard,
  `MAPLE0101` invalid token (the lexer), `MAPLE0102` unexpected token (the
  parser) — and **`MAPLE05xx` semantics** exactly as SPEC §13 defines them
  (`0501`–`0515`). The catalog (`crates/maple-core/data/errors.json`) is
  seeded with all 18 entries so `maple explain` has data to grow on; certainty
  grades: `0511` (syntactic best effort) and `0515` (observed-behaviour
  heuristic) are `probable` with cause lists, everything else `definite` with
  a fix, per Mint's D124 honesty rule (which the copied catalog tests enforce).
- **Why:** SPEC fixes only the `05xx` block; the parser needs codes for the
  two failure classes it owns, and Mint's pattern (one JSON catalog feeding
  explain/docs/certainty) means seeding it once is cheaper than retrofitting.
  Mint's own numbering is not copied: Mint's `MINT0101` is a build-edit
  invariant, which Maple does not have yet, so Maple's `01xx` block means
  "syntax" end to end.
- **Alternatives:** parse errors without codes (violates O-13's single
  prefix and gives `explain` nothing to look up); Mint's exact numbers
  (carries meanings from a different language).
- **How to overrule:** renumber the `01xx` block before anyone's tooling
  depends on it; re-grade any certainty in `errors.json` (the honesty tests
  follow automatically).
- **Affects:** `crates/maple-core/data/errors.json`, `catalog.rs` tests,
  `lexer.rs` (invalid token = `MAPLE0101`), copied `diagnostics.rs` test
  fixtures (now cite `MAPLE0511` rather than Mint codes).
- **importance:** medium
- **changes-syntax:** no

## D039 — Parser construction: contextual dispatch, `!` lexing, list separation (2026-12-09, R1-M2)

- **What:** three implementation choices for the §16 parser. (1) **Contextual
  dispatch**: the lexer reserves nothing (Mint's rule); at statement position
  a word starts a Maple construct only when its lookahead matches
  (`component` + name + `{`/`:`, `on` always, `enable` + name, ...), otherwise
  it parses as Luau — so `local on = 1` and `component = 5` keep working.
  (2) **`!` lexing**: full_moon's Luau lexer has no `!` symbol (it would be a
  fatal token error), so the copied lexer substitutes bare `!` with `?`
  (one byte for one byte, offsets unchanged; token text still slices the
  original source) before lexing; `# !` in a shebang is skipped. (3) **Phase
  and startup lists** (`schedule X { A B }`, `PreStartup { a b }`) accept any
  separation — SPEC §16 does not put them under the §1.3 comma rule, the
  draft writes them one per line, and Round 0's accepted goldens write them
  space-separated on one line; ObjectBody/QueryBody keep the strict rule
  (golden 02's negative still fails without its comma).
- **Why:** (1) is how Mint's parser survives shared keywords and is the only
  approach the SPEC's "contextual keywords" note allows. (2) is forced:
  `!Dead` cannot tokenize otherwise, and byte-preserving substitution keeps
  every span exact (no offset arithmetic to get wrong). (3) follows the
  contracts that exist: SPEC §16's grammar for these lists has no comma
  requirement, and the goldens (accepted M5 input) pin space separation.
- **Alternatives:** reserve `Maple` keywords in the lexer (breaks `local on =
  1`); pre-process `!` in the parser instead (the lexer would still fail);
  enforce commas in schedule lists (would reject golden 01/02 as written —
  rejected: goldens are the acceptance).
- **How to overrule:** reserve keywords in `data/keywords.json` + lexer and
  re-run the draft fixtures; require commas in schedule lists and rewrite the
  affected goldens in the same change.
- **Affects:** `crates/maple-core/src/{lexer,parser}.rs`, tests
  (`draft_examples.rs` splits golden inputs on `-- ==== FILE:` markers —
  that is the Round 0 multi-file format, not new syntax).
- **importance:** medium
- **changes-syntax:** no

## D040 — Emitter line model: scaffolding placement, spill rules, source-map shape (2026-12-09, R1-M4)

- **What:** the emitter's line model (O-12), where generated scaffolding
  goes, and the source-map format. (1) The emitter works on whole input
  lines: every output line corresponds to one input line; a construct emits
  on its anchor line and may spill `;`-joined onto following
  structure/blank lines, never past the next checked body line. (2)
  Scaffolding placement: prelude groups (strict, requires, `Gen`, build
  open, opts, registry locals, setup chain, binding bootstrap, listener
  tables) pack top-down into the free lines above the first block; when
  free lines run out the remaining groups `;`-join into the last free line;
  with zero free lines (a file whose first line is logic — the M4 demo) the
  whole prelude merges onto that first line as a `;`-prefix, `--!strict`
  dropped because a comment cannot share a `;` line, preserving every line
  number. Hoisted declarations leave a blank/comment pad at their line
  (rule 2 of O-12). If a construct still cannot fit before the next
  checked line, the emitter reports `MAPLE0103` ("compiler edit changed the
  source line count — report this compiler bug") and refuses: shifting
  lines silently would break O-12. (3) The source map is JSON in Mint's
  `sourcemap.rs` shape (`source`, `version`, `lineCount`, `remap:
  [[outLine, srcLine], ...]` for whole-line rewrites, `generated: [{start,
  end, reference, mapTo}]` for lines past the source), consumed by
  `maple map` in M6.
- **Why:** O-12 (the plan reuses Mint's edit model) needs a mechanical rule
  the harness can check; the zero-free-lines case is required by plan M4
  ("decide and document where generated scaffolding goes ... show it on at
  least one file with no leading comments"); Mint's map format keeps
  `maple map` and any luau-lsp integration honest without inventing a
  format (F-04; runtime assets are D041).
- **Alternatives:** (a) pad a generated line above line 1 — shifts every
  logic line, breaks O-12; (b) put the prelude after the logic with
  forward declarations — the register closures capture `sched` lexically,
  so a later `local sched` is out of scope (rejected); (c) a bespoke map
  format — extra work for no reader yet.
- **How to overrule:** change the plan/SPEC rule for generated content
  placement, re-run `scripts/check-all.sh` (the real-output line check in
  the gate fails if the model regresses), and revise this entry; the
  MAPLE0103 row would move with it.
- **importance:** high
- **changes-syntax:** no

## D041 — Runtime assets bundled into the compiler (Mint's `runtime_assets.rs` pattern) (2026-12-09, R1-M4)

- **What:** runtime assets ship the way Mint's do (F-04):
  `maple-core/src/runtime_assets.rs` bakes `maple/runtime/{scheduler,
  events,binding,observer}.luau`, `maple/runtime/tests/*`, and
  `vendor/jecs/src/jecs` into the compiler with `include_str!`, behind a
  `manifest.json` with a dependency closure (`collect(names) ->
  Vec<(path, bytes)>`), normalised to LF, written into the build output by
  `maple build` (M6) and by the M4 codegen tests. A `lune: bool` flag
  rewrites `require(script.Parent.X)`-style paths to `"./X"` when needed;
  Maple's current runtime already uses relative paths, so no rewrite
  applies today (kept for parity with Mint's `runtime_assets.rs`).
- **Why:** the plan requires "the runtime copied into the build output the
  way Mint ships its runtime assets"; bundling means a build works outside
  the repo checkout; the manifest keeps the dependency closure explicit and
  testable, and LF normalisation keeps output independent of the checkout
  (Mint's lesson, `runtime_assets.rs:60-67`).
- **Alternatives:** (a) copy files at build time from a fixed repo path —
  breaks builds outside the checkout; (b) depend on the project's own Rojo
  tree — the compiler then cannot run standalone.
- **How to overrule:** switch `maple build` to filesystem copying and
  delete the include_str bundling; `cargo test -p maple-core
  runtime_assets` and the M4 codegen tests would be updated with it.
- **importance:** medium
- **changes-syntax:** no

## D042 — Build output layout and per-side boot modules (2026-12-09, R1-M4)

- **What:** the shape `maple build` (M6) writes, and the entry-point
  modules. Output layout mirrors this repository so bundled bytes keep
  their own requires working unchanged: `<out>/maple/{gen.luau,
  registry.luau, boot-server.luau, boot-client.luau, runtime/*.luau,
  <source>.map.json}` plus `<out>/vendor/jecs/src/jecs.luau` — from
  `<out>/maple/runtime/` the runtime's `require("../../vendor/jecs/src/jecs")`
  resolves to `<out>/vendor/...` exactly as it does in the checkout (D041:
  vendor/runtime bytes are never edited). `gen.luau` is emitted with
  `runtime_prefix = "./runtime"` (the golden harness keeps
  `../../runtime`). Boots (`emit_boot_modules`, D040's companion): each
  requires jecs + registry + Gen, calls `Registry.register()`, picks the
  default world (or a fresh `jecs.world()` when the project has no
  `@world` file), gets RunService, and returns
  `Gen.build(world, runService, { side = ... })`. A `@side @client` file
  gets only `boot-client.luau`; a side-less or `@shared` file gets both —
  the side is fixed at build time so the server half of a client-only
  project can never start (the runtime rejection stays MAPLE0502,
  asserted by the 09-side harness).
- **Why:** M6/M8 need a runnable entry point without hand-writing
  wiring; mirroring the checkout layout is the only way to satisfy D041's
  unchanged-bytes rule while the runtime's relative jecs require stays
  intact; build-time side selection keeps the `declareEvent` failure
  semantic observable (SPEC §13).
- **Alternatives:** (a) flat output (`<out>/runtime` + `<out>/vendor`)
  with patched requires — rejected: rewrites bundled bytes (D041) and
  diverges test vs build layouts; (b) one shared boot that picks the side
  at runtime — rejected: a client-only project must not be startable on
  the server at all; (c) expected08's `Gen.exclusiveTerm()` helper for
  `@exclusive` relations — rejected: CODEGEN_NOTES r7 pins
  `world:add(R, jecs.Exclusive)` in the prelude; expected08 stays the
  readability reference and the delta goes to GOLDEN_DIFF (M5).
- **How to overrule:** change `emit_boot_modules` /
  `runtime_assets::write_runtime_assets` / the `EmitOptions.runtime_prefix`
  passed by `maple build`, plus `tests/codegen_build.rs`.
- **importance:** medium
- **changes-syntax:** no

## D043 — R1-M6 ships build/check/init/map/explain; doctor and watch are cut

- **What:** The M6 CLI delivers `maple build` (D042 layout: `<out>/maple/{gen,registry,boot-*}.luau`, `<out>/maple/runtime/*`, `<out>/vendor/jecs/*`, plus `gen.luau.map.json`), `maple check` (one analyze pass over all `-- ==== FILE:` chunks + a generated-code pass that runs `luau-lsp analyze` on the emitted `gen.luau` and maps every diagnostic back to its source line under O-12 — Q13; skipped with a note when `luau-lsp` is absent, which is the CI gate's situation), `maple init` (starter `main.mple` with `@schedule` + `on Update()`), `maple map <gen.luau.map.json> <line>` (identity under O-12, `rewritten` flag from `remap`, generated lines report `mapTo`), and the existing `maple explain`. `doctor` and `watch` are cut.
- **Why:** ROUND1_PLAN's cut order lists "M6 watch/doctor" first among cuttable M6 items, and neither is needed by M7–M9 or by any golden. The Q13 mapping is trivially correct because O-12 guarantees lines never move: a generated line within the source's line count *is* that source line; lines past it resolve through the map's generated range.
- **Alternatives:** (a) ship doctor/watch too — more surface, no consumer; (b) make `check` shell out to a hypothetical `luau-lp` binary — no such binary exists here (F-03: verified by running `luau-lsp --version` = 1.70.1 from `docs/MINT/tools`), so `luau-lsp analyze` is the checker; (c) fail `check` when `luau-lsp` is missing — rejected because the CI gate has no luau-lsp (workflow comments state this), so CI would go red on a tool that is optional by design.
- **How to overrule:** re-add `doctor`/`watch` under `crates/maple-cli/src/`, or change the check pipeline (e.g. require luau-lsp) by editing `src/check.rs` and `tests/commands.rs`.
- **importance:** medium
- **changes-syntax:** no

## D044 — Signals ship with Mint's Signal runtime and vendored SignalPlus (N9/O-20)

- **What:** `signal Name(params)` (already parsed, SPEC §16) now emits: a module-scope `local Signal = require("<runtime>/Signal")`, a build-local `local Name = Signal.new()` per declaration, and a bundle key `signals = { Name = Name }`; `Name:Fire(...)` / `Name:Connect(fn)` pass through unchanged (SPEC §7.4). The runtime is `docs/MINT/runtime/Signal.luau` copied under O-19 with its require adapted to `../../vendor/signalplus/source` (the repo/output layout: runtime beside `vendor/`, two levels up — same shape as `binding.luau`'s jecs require). `runtime_assets` now bundles 7 files (adds `maple/runtime/Signal.luau` + `vendor/signalplus/source/init.luau`, bytes unchanged). Golden `22-signal` + behavioural test: handler Fire reaches a test-side Connect, test-side Fire too, Disconnect stops delivery — all on real compiler output.
- **Why:** N9/O-20 (SPEC §15) selects "implement in Round 1 with Mint's module" (D024's alternative (a)); the draft keeps the keyword and the module exists and is proven. Signals are build-local (returned in the bundle) for the same reason events are: one instance per `Gen.build`, observable by tests, no module-scope state shared across worlds. SignalPlus (I-06, vendored `vendor/signalplus`) reads `script:GetAttribute("Deferred")` at load and `task.spawn`/`task.defer` at fire time — neither global exists outside Roblox. Mint's own round15 harness (`round15_real.rs:829`) shims them via `getfenv(0)`; the behavioural test prepends the same shim, so the vendored bytes stay untouched.
- **Alternatives:** (a) patch `vendor/signalplus/source/init.luau` to tolerate a nil `script` — rejected: vendored bytes stay byte-identical to upstream (THIRD_PARTY_NOTICES can then say so without caveats); (b) drop the signal keyword (N9 option (b)) — rejected: the module is proven and the draft keeps it; (c) module-scope signals returned through `Gen` — rejected: not per-build, and the bundle already carries per-build state (events, observers, cursors).
- **How to overrule:** change the emit in `codegen.rs` (`prelude_groups` + the `signals` bundle key), the copied `maple/runtime/Signal.luau`, or the shim in `tests/codegen_behaviour.rs`; the golden pins the shape.
- **importance:** high
- **changes-syntax:** no

## D045 — M8 example: `@collection` renamed tags bind the Roblox name; observe statement bodies span their source lines; decl-only projects still open `Gen.build`

- **What:** Three codegen corrections surfaced by building `examples/first-game` with the real CLI:
  1. **`@collection("EnemyNPC") tag Enemy`** now emits `binding:bindTag("EnemyNPC", opts.Enemy)` — the Roblox tag from the attribute's string argument, the Maple component from the tag declaration (SPEC §8.2). Before this, the scan dropped the string argument and bound the Maple name as the Roblox tag (`bindTag("Enemy", …)`), which would never match the tagged Part; the old last-ident logic could also push the same tag twice. `collection_tags` is now `Vec<(roblox_name, maple_name)>`.
  2. **`observe` with a statement body** spans its closure across the source lines: the open line carries `Observer.new(…, onEnter = function(e) <binds>`, the body statements keep their own lines (rewritten in place), and the source `end` line carries `end, onLeave = function() end })`. Previously the body statements were joined into the open line *and* left in place — duplicated code that sat outside the closure (comment-only bodies like golden 19 were unaffected, which is why M5 passed).
  3. **A project with no blocks** (decl-only input) dropped the remaining prelude groups — `local Gen = {}` / `function Gen.build` never opened, leaving a stray `end` that luau-lsp rejected. The leftovers now become generated lines before the postlude (past-source lines are generated under D040 anyway).
- **Why:** each is a conformance fix against an existing SPEC/CODEGEN_NOTES rule (§8.2, the line model, D040), discovered only when a real multi-feature project (the M8 example) ran through `maple build` + `maple check`.
- **Alternatives:** (a) keep the one-line observe join and forbid statement bodies — rejected: the draft allows arbitrary bodies; (b) special-case `@collection` renames in the analyzer instead of codegen — rejected: the binding is a codegen fact; (c) reject decl-only inputs — rejected: goldens like a bare registry compile, and `maple init` scaffolds are legal projects.
- **How to overrule:** revert the three sites in `codegen.rs` (`collection_tags` scan + emit, `emit_observe`, the `prelude_leftover` branch); `examples/first-game` + `tests/commands.rs::studio_example_builds` pin them.
- **importance:** medium
- **changes-syntax:** no

## D046 — External-tool lookup in tests: env var, then PATH, then local paths; skip with a loud note unless MAPLE_REQUIRE_TOOLS=1

- **What:** Fixes the root cause of the Round 1 owner gate failure (`emit_all_goldens_and_check_lines` panicked on a hardcoded `root.join("docs/MINT/tools/lune")` while the owner's lune 0.11.1 lives on PATH via `~/.rokit`). All lune lookups in Rust tests and shell selftests now follow one order: **`$MAPLE_LUNE` env var, then `PATH`, then known local paths** (`docs/MINT/tools/lune`, `tools/lune`) — implemented once in `crates/maple-core/tests/common/mod.rs` and used by `codegen_goldens.rs` and `codegen_behaviour.rs` (no test hardcodes an install path anymore). Policy when lune is absent: **default = skip the lune-dependent part with a loud `SKIP:` note naming the lookup and the flag**, so plain `cargo test` in CI rust jobs that never install Lune stays green; **`MAPLE_REQUIRE_TOOLS=1` (exported by `scripts/check-all.sh`) turns the skip into a failure**, so the gate can never silently drop checks. The same policy guards the lune run at the end of `scripts/selftest-line-correspondence.sh`, and that script's `source docs/MINT/tools/env.sh` is now guarded (it used to die at line 6 when the tools dir was absent). `codegen_behaviour` skips its whole run before emitting (emitting is covered separately by `codegen_goldens`, whose emit step runs unconditionally); `codegen_goldens` still emits all goldens and only the line-correspondence leg is skippable. Regression: `tests/tool_lookup.rs` unit-tests the pure lookup/policy functions, `scripts/selftest-gate-wiring.sh` pins the wiring, `scripts/selftest-versions.sh`/`scripts/selftest-clean-tree.sh` cover the D047 checks.
- **Why:** the owner's machine (and any plain `cargo test`) has no `docs/MINT/tools/`; the gate, however, must hard-fail without its tools. One shared lookup with an explicit require-flag satisfies both without two divergent code paths; the previous divergence (gate discovered lune from PATH since `55767ba`, the test did not) is exactly what made the owner's gate red while the same tests passed in CI.
- **Alternatives:** (a) always fail when lune is missing — rejected: breaks the owner's explicit requirement that plain `cargo test` in CI rust jobs without Lune stays green; (b) always skip — rejected: the gate would silently stop running its behavioural and line-correspondence checks; (c) copy the PATH-first logic into each test file — rejected: the copy-drift is what caused this bug; (d) require `docs/MINT/scripts/setup-tools.sh` on every machine — rejected: not everyone installs Mint's tool dir, and PATH installs (rokit) are legitimate.
- **How to overrule:** change the lookup order or default policy in `crates/maple-core/tests/common/mod.rs` (`resolve`/`outcome`) and the `MAPLE_REQUIRE_TOOLS` export in `scripts/check-all.sh`; `tests/tool_lookup.rs` and `scripts/selftest-gate-wiring.sh` will fail until they match, which is the point.
- **importance:** medium
- **changes-syntax:** no

## D047 — Gate hardening: --locked cargo, stated+checked tool versions, post-gate tracked-tree cleanliness

- **What:** Three additions to `scripts/check-all.sh`, each with a mutation selftest: (1) `cargo build`/`cargo test` now run with **`--locked`** (and `selftest-cargo-gate.sh` mirrors the flag on this workspace), so a stale `Cargo.lock` fails the gate instead of being silently rewritten — the other half of the owner's dirty-` M Cargo.lock` evidence; the lock is committed up to date (the owner's cargo 1.100.0 resolution, `d04401c`). (2) **`scripts/check-versions.sh`** runs first and *states* the versions in use and *checks* them against the pins read from `docs/MINT/scripts/setup-tools.sh` (`RUST_PIN`, the lune fetch line — single source of truth): below-pin without a fallback marker = FAIL; below-pin **with** setup-tools.sh's restricted-egress marker (`.fallback.json`/`.binary-fallback.json`) = WARNING and pass, mirroring the installer's own policy; missing tool = FAIL (the gate runs both). Overrides `MAPLE_LUNE`/`MAPLE_CARGO`/`MAPLE_MINT_TOOLS_DIR` exist for `scripts/selftest-versions.sh`. (3) **`scripts/check-clean-tree.sh`** runs last and fails the gate if the **tracked** working tree is dirty afterwards (`git status --porcelain --untracked-files=no`): a check that mutated a committed file is caught; untracked scratch is deliberately ignored because CI tees `gate.log` into the workspace while the gate runs and tests write git-ignored outputs. Covered by `scripts/selftest-clean-tree.sh` (clean/untracked/modification/deletion/non-repo cases).
- **Why:** the owner's gate left ` M Cargo.lock` and ran with whatever tools happened to be on PATH, with no statement of what "correct" means. `--locked` makes the lockfile a contract; the version check makes tool pins visible on every run (owner: cargo 1.100.0 + lune 0.11.1 via `~/.rokit`, sandbox: marked offline fallbacks) instead of silently depending on sandbox-only paths; the clean-tree check generalizes the dirty-lock symptom into a gate invariant.
- **Alternatives:** (a) exact-version equality for every tool — rejected: fails the owner's 1.100.0 (above pin) and the documented restricted-egress fallbacks (below pin, marked); (b) fail on any untracked file too — rejected: breaks CI, which writes `gate.log` into the workspace mid-run; (c) only `--locked` without the other two — rejected: versions stay unstated and non-lock mutations stay invisible; (d) run the clean-tree check before the selftests — rejected: the selftests are part of the gate and must not be able to leave dirt behind either.
- **How to overrule:** edit or drop the three call sites in `scripts/check-all.sh`; `scripts/selftest-gate-wiring.sh` pins `--locked` (≥2 occurrences), both script calls, and the `MAPLE_REQUIRE_TOOLS=1` export, so removal turns the gate red until the selftest is deliberately changed too.
- **importance:** medium
- **changes-syntax:** no

## D048 — `maple build` defaults to the Roblox target: instance requires through the input's Rojo project; `--target lune` keeps the file-path output

- **What:** O-23 implemented. `EmitOptions` gains `target: BuildTarget` (`Roblox` | `Lune`), `rojo: Option<RojoMap>`, `out_dir`, and `errors: RefCell<Vec<String>>`; a new `EmitOptions::require(from, to, lune_expr)` returns the Lune expression unchanged on the Lune target and an instance chain (`require(script.Parent...)`, cross-service `game:GetService(...)`) on the Roblox target, resolved by `crates/maple-core/src/rojo.rs` (a port of Mint's `RojoMap::load`/`instance_path`/`module_require`/`access`, evidence: `docs/MINT/crates/mint-core/src/rojo.rs`, unit-tested 4 ways). Every require site (gen prelude, registry, boots) routes through it; failures accumulate in `opts.errors` and the CLI aborts **before writing any file** (`take_errors`). The CLI's `maple build` default target is **roblox** with Rojo discovery at `<input dir>/default.project.json` (or `--rojo <project.json>`); a missing project is a loud error naming the three ways out (scaffold via `maple init`, `--rojo`, `--target lune`). `--target lune` reproduces the previous file-path output byte-for-byte (goldens, gate, headless tests unchanged). Two supporting fixes: `maple init` now scaffolds `default.project.json` (shape of the example — `Maple` and `Vendor` are **siblings** under `ReplicatedStorage`, which is what the emitted `script.Parent.Parent.Vendor...` chains resolve against), and the default `-o` became `<input dir>/out` (D042) so the default build writes exactly where the scaffolded project's `$path` points. The struct-level `Default` stays **Lune** (self-contained; no existing caller relied on a Roblox default — verified, zero `EmitOptions::default()` call sites), the CLI sets Roblox explicitly.
- **Why:** O-23 (owner): the default build must produce modules that find each other through Roblox instance requires, copied from Mint's approach, with `--target lune` for goldens/gate/headless. Discovery at the input's project file is SPEC-7.2; hermetic tests pass `--rojo` with a temp project (relative `$path`s) so they never write the example's `out/`.
- **Alternatives:** (a) default `lune` + `--target roblox` — rejected: inverts O-23's default; (b) struct `Default` = Roblox — rejected: goldens/tests construct options with struct-update syntax and must stay runnable without a Rojo project; (c) require a Rojo project on both targets — rejected: the Lune target is deliberately self-contained; (d) emit `game:GetService` chains only — rejected: Mint resolves same-service modules `script`-relative and so do we (unit tests pin both shapes plus `WaitForChild` wait mode and ambiguity errors).
- **How to overrule:** flip the default in `crates/maple-cli/src/main.rs` (`let mut target = BuildTarget::...`) and/or the discovery branch in `crates/maple-cli/src/build.rs`; `tests/roblox_target.rs` and `studio_example_builds` pin the current behaviour (no file-path requires in roblox output; roundtrip build needs the scaffolded project).
- **importance:** high
- **changes-syntax:** yes (new `--target`/`--rojo` flags; default output style changes)

## D049 — Roblox target rewrites the copied runtime/vendor file-path requires at build time; repository sources stay Lune-shaped

- **What:** On the Roblox target, after the D042 layout is written, `rewrite_output_requires` (in `crates/maple-cli/src/build.rs`) walks every `.luau` in the output and replaces file-path `require("...")` literals — the three in the shipped runtime (`Signal.luau` → SignalPlus, `binding.luau`/`observer.luau` → jecs) — with the instance expression the Rojo map resolves for that pair. Generated `gen`/`registry`/`boot-*` are already instance-shaped at emission; `maple/runtime/*` and `vendor/**` bytes in the repository remain the Lune-style file-path form (D041: bytes unchanged), so the Lune target, the goldens and the runtime's own tests keep working; only the build output differs. Unresolvable pairs surface through the same `take_errors` abort as emission (before the success line).
- **Why:** Roblox cannot resolve `require("../../vendor/...")`; Mint's runtime ships Roblox requires because Mint's runtime is not shared with a file-path target. Sharing one runtime byte-set across both targets means the transformation belongs to the build, not the sources.
- **Alternatives:** (a) rewrite the repository sources — rejected: breaks every Lune test/golden and D041's unchanged-bytes contract; (b) maintain two runtime trees — rejected: silent drift; (c) a runtime-side require shim (`if game then ... else ...`) — rejected: indirection Mint does not need, and `game` probing is unreliable in mixed contexts; (d) only emit instance requires and leave copied files untouched — rejected: the copied files are exactly what the boot requires through (harness evidence: `binding.luau:22` must resolve).
- **How to overrule:** remove the `if opts.target == BuildTarget::Roblox` block in `build::run` / `rewrite_output_requires`; the roblox_target test's no-file-path walk fails immediately if any `require(".` survives.
- **importance:** high
- **changes-syntax:** no

## D050 — Generated boot passes `side`, `collectionService` and every registry export to `Gen.build`

- **What:** The boot module now builds `local opts = { side = "...", collectionService = game:GetService("CollectionService") }`, copies each `Registry.register()` export (components, worlds) into `opts`, and calls `Gen.build(world, runService, opts)`. Two latent bugs fixed (both masked by STUDIO_CHECK S6 never running): (1) `Binding.new(world, opts.collectionService, ...)` / `bindTag` crash on a nil CollectionService as soon as a project has `@collection` tags (the example does); (2) `bindTag: the Maple tag component is required (O-18)` because the boot did not forward the registry's components while the generated locals read `opts.<name>` — caught the moment the instance-require boot actually ran (roblox-harness). Goldens are unaffected: they call `Gen.build` directly with their own opts and never compare boot output.
- **Why:** the boot is the only Roblox-context place with `game` (the Lune goldens have none — a `game:GetService` fallback inside `Gen.build` or `binding.luau` would break them), and the registry exports are the components `Gen.build`'s `opts.<name>` locals are documented to read (CODEGEN_NOTES: registry/external locals).
- **Alternatives:** (a) lazily create components inside `bindTag` — rejected: hides missing wiring and changes shared runtime bytes; (b) `Gen.build` takes the registry module — rejected: golden tests build without one; (c) `collectionService = game and game:GetService(...)` inside Gen.build — rejected: `game` does not exist under Lune goldens and the probe is fragile; (d) leave the crash for M2's example rebuild — rejected: the default target must boot the shipped example (O-23 evidence (a)).
- **How to overrule:** revert the opts block in `emit_boot_modules` (`crates/maple-core/src/codegen.rs`); `maple/codegen/roblox-harness.lua` fails on the next run (bindTag/nil-service), so the change is pinned by evidence, not just text.
- **importance:** high
- **changes-syntax:** no

## D051 — Rojo tool lookup in tests follows the D046 order under `MAPLE_ROJO`

- **What:** The `rojo build` leg of `tests/roblox_target.rs` looks the tool up as `$MAPLE_ROJO`, then `PATH`, then `docs/MINT/tools/rojo` — the D046 order and policy verbatim (loud `SKIP-NOTE` naming the flag by default, hard failure under `MAPLE_REQUIRE_TOOLS=1`, which the gate sets). Lune lookups in the same test use `MAPLE_LUNE` (D046's name). Both M1 tool legs therefore stay green in plain CI `cargo test` and mandatory in the gate.
- **Why:** M1 evidence (b) needs `rojo build` when the tool exists; the owner's standing rule for tool lookup (env → PATH → known local, skip-with-note unless required) applies to every tool, not just Lune.
- **Alternatives:** (a) hardcode `docs/MINT/tools/rojo` — rejected: breaks the owner's PATH-installed rojo 7.7.1 and re-opens D046's root cause; (b) drop the leg when rojo is missing without a note — rejected: silent evidence loss.
- **How to overrule:** change `lookup_tool`/`missing_tool` in `crates/maple-cli/tests/roblox_target.rs`; `selftest-gate-wiring.sh` pins `MAPLE_REQUIRE_TOOLS=1` export, not this test, so a policy change needs this decision updated too.
- **importance:** medium
- **changes-syntax:** no

## D052 — M3 typecheck gate: luau-lsp under SolverV2 with a key-set allowlist; every other finding class classified in TYPECHECK.md

- **What:** `luau-lsp analyze --flag:LuauSolverV2=true --definitions docs/MINT/spikes/analyze/globalTypes.d.luau` runs over the real output of every golden (Lune), the Roblox-target golden output, and the built example (Roblox, with rojo sourcemaps) inside the gate, as `scripts/selftest-typecheck.sh` (auto-discovered by check-all's selftest loop). Findings are normalised to key `<scope>/<path>: <Kind>: <message>` (line/column and sourcemap annotations stripped) and the key set must EQUAL `docs/maple/typecheck-allowlist.txt` — new key fails, stale key fails, and the script mutates a synthetic finding to prove the comparison can fail. Test scaffolding (`*.test.luau`, `golden_harness`, `runtime/tests`) is out of scope; vendor findings are baselined as keys. Result: 15 keys (11 generated `LocalUnused` + 4 vendor), 0 type errors in generated/runtime code. Full classification and the eleven fixes: `docs/maple/TYPECHECK.md`.
- **Why:** the M3 plan requires "classify every other finding … fix compiler/runtime typing where user code sees it … zero-new-findings check in the gate (allowlist-diff, else say how it runs)". luau-lsp exits 1 on *any* diagnostic, so an exit-code gate is impossible; key-set equality is the allowlist-diff. Line-insensitive keys keep codegen line drift from masquerading as a new finding while still catching any new file/kind/message.
- **Alternatives:** (a) gate on exit code — impossible (lints exit 1); (b) exclude all lints and gate only `TypeError` — rejected: a new `LocalUnused` in code we never emitted before should fail; (c) allowlist with line numbers — rejected: every prelude change would churn the file without any semantic change; (d) fix the 11 `LocalUnused` instead of baselining — rejected for source-mirrored ones (fixing would desync output from input under O-12) and deferred-with-reason for the uniform registry locals (dropping a possibly-needed local is a correctness risk; recorded in TYPECHECK.md + BACKLOG).
- **How to overrule:** edit `scripts/selftest-typecheck.sh` (scope, exclusions, key format) and/or regenerate `docs/maple/typecheck-allowlist.txt` with `--update`; TYPECHECK.md must be updated in the same change (the gate's classification table is the contract).
- **importance:** high
- **changes-syntax:** no

## D053 — Reading-list decision ids are generated from importance + changes-syntax, not hand-maintained

- **What:** `scripts/gen-round-summary.sh` now fills the reading list's decision enumeration (ROUND_SUMMARY item 6) from `DECISIONS.md` itself: every id with `importance: high` **or** `changes-syntax: yes`, ascending. The hand-written list (D008…D044, ten ids) was already stale — it missed D048–D052 — which is exactly the failure mode this removes; the same generated value feeds `--check`, so a decision added without regenerating still fails the gate.
- **Why:** M4 requires the reading list to come from the DECISIONS data instead of by hand while keeping the gate check; `parse_decisions()` already extracted both fields for the ranked section, so the enumeration is pure derivation. Rule choice (high ∪ syntax-changing): the ranked section already shows importance tiers, and `changes-syntax: no` high decisions (the majority) are the ones an owner must read before touching behaviour; syntax-changing medium/low decisions change what code looks like and belong in the same skim.
- **Alternatives:** (a) only `importance: high` — rejected: drops syntax-changing mediums (e.g. flag renames) the plan explicitly asks for; (b) only `changes-syntax: yes` — rejected: drops behaviour-shaping high calls; (c) keep authoring by hand — rejected: proven stale; (d) sort newest-first like the ranked section — rejected: reading order follows decision chronology.
- **How to overrule:** change the predicate/order in `render()` (the `reading_ids` comprehension) and regenerate; `selftest-round-summary.sh` pins that a stale summary fails.
- **importance:** medium
- **changes-syntax:** no
