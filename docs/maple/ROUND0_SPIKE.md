# Round 0 spike (M0)

Format per `AGENT_WORKFLOW.md` §3.3: claim, evidence (command + real output, or file:line), classification, covering test. Findings are written as soon as they are obtained. Evidence here comes from real runs in this sandbox unless labelled otherwise.

## A. Environment

### A1. Installed tools vs Mint's pins

- **Claim:** The sandbox starts with only `node`/`npm`/`python3`/`git`/`gh`; no rustc, cargo, lune, luau-lsp, rojo, wally, stylua, selene.
- **Evidence (run):** `which rustc cargo lune luau-lsp rojo wally node npm stylua selene` → only `/usr/local/bin/node`, `/usr/local/bin/npm`; `node --version` → `v22.22.3`; `python3 --version` → `Python 3.11.2`; `rustc/cargo/lune/luau-lsp/rojo/wally/stylua/selene` all `command not found`. A filesystem search (`find / -xdev -name cargo|lune|luau-lsp|rustc`) found no pre-installed copies outside the workspace.
- **Mint's pins (source):** `docs/MINT/README.md:166-175` — Rust 1.99.1 (pinned in `docs/MINT/rust-toolchain.toml`), luau-lsp 1.70.1, Lune 0.11.1, Rojo 7.7.1. Sandbox fallbacks Mint documents: Rust 1.97.0, Lune 0.10.5, Rojo 7.7.0 (`docs/MINT/README.md:175`).
- **Status:** being remediated — `docs/MINT/scripts/setup-tools.sh` with `MINT_SANDBOX_OFFLINE=1` is running in the background (Rust 1.97.0 from PyPI wheels via `scripts/bootstrap-offline.py rust`; luau-lsp built from source; Lune/Rojo from the checksum-verified mirror repo `madswibejespersen-gif/roblox-lab-tools` because GitHub release-asset redirects are blocked). Results recorded in A5 when it finishes.
- **Classification:** environment.
- **Test:** the gate itself (`check-all.sh` requires cargo).

### A2. Reachable hosts (egress allowlist)

- **Claim:** Only the allowed hosts are reachable; GitHub release assets and crates.io are not.
- **Evidence (run):** `curl -s -o /dev/null -w '%{http_code}' --max-time 6 https://<host>`:
  - `github.com` → 200, `codeload.github.com` → 301, `api.github.com` → 200, `registry.npmjs.org` → 200, `pypi.org` → 200, `files.pythonhosted.org` → 404 (host reachable, root path 404).
  - `objects.githubusercontent.com` → 000 (blocked), `release-assets.githubusercontent.com` → SSL error in setup log (`curl: (35) OpenSSL SSL_connect: SSL_ERROR_SYSCALL`), `sh.rust-lang.org` → 000, `static.rust-lang.org` → 000, `index.crates.io` → 000, `static.crates.io` → 000, `docs.rs` → 000, `raw.githubusercontent.com` → 000.
- **Consequence:** GitHub *release binaries* cannot be downloaded (redirect target blocked), but git clone / codeload tarballs / the GitHub API work. crates.io is unreachable → Mint's documented restricted-egress path (`MINT_SANDBOX_OFFLINE=1` Git-source vendor tree, Mint D003) is the only way to build Mint here.
- **Classification:** environment.
- **Test:** n/a (network property).

### A3. Imported Mint gate — baseline run (unchanged)

- **Claim:** The imported Mint gate cannot start in this sandbox without tool setup; baseline result is EXIT=2 with one line of output.
- **Evidence (run):** `bash docs/MINT/scripts/check-all.sh > /tmp/gate-baseline.log 2>&1` → `EXIT=2`, log content: `Run scripts/setup-tools.sh first.` (this is `check-all.sh`'s `command -v cargo` guard, `docs/MINT/scripts/check-all.sh:7`).
- **Note on path:** the plan calls the gate `scripts/check-all.sh`; in this repository the Mint import lives entirely under `docs/MINT/`, so the real path is **`docs/MINT/scripts/check-all.sh`** (recorded in `PROGRESS.md`).
- **Classification:** environment (no cargo yet); NOT caused by the import.
- **Test:** re-run at end of M0 (after setup) and at each milestone; both results recorded.

### A4. Imported CI workflows

- **Claim:** Mint ships two workflows, but **GitHub does not run them from a subdirectory** — the repository has had 0 workflow runs.
- **Evidence:**
  - Files: `docs/MINT/.github/workflows/ci.yml`, `docs/MINT/.github/workflows/site.yml` (GitHub only executes workflows under the repository-root `.github/workflows/`; there is no root `.github/` in this repo — `ls -la` at repo root shows only `.git`, `LICENSE`, `docs/`, `vendor/`).
  - `gh api repos/I3yne/Maple/actions/runs --jq '.total_count'` → `0`.
  - `ci.yml` jobs (exact names): `Rust (${{ matrix.os }})` with matrix `os: [ubuntu-latest, windows-latest]`, `Catalog and extension`, `Zed extension`, `Docs site`. Triggers: `push: branches: [main]`, `pull_request`.
  - `site.yml` jobs: `build`, `deploy`. Triggers: `push: branches: [main]`, `workflow_dispatch`; both jobs run only when the repository variable `MINT_PAGES` is `enabled` (comment in the file), otherwise skipped.
- **Decision required (made in D001):** whether/ how to adapt these for Maple — see `DECISIONS.md`.
- **Classification:** environment (repository layout), by design in Mint's own repo.
- **Test:** after adaptation, a PR run must exist (checked via `gh api`).

### A5. Tool setup result

- **Claim:** Mint's own restricted-egress bootstrap succeeded; tool versions are Rust 1.97.0 (fallback, pin 1.99.1), luau-lsp **1.70.1 (matches pin)**, Lune 0.10.5 (fallback, pin 0.11.1), Rojo 7.7.0 (fallback, pin 7.7.1).
- **Evidence (run):** `cd docs/MINT && MINT_SANDBOX_OFFLINE=1 MINT_ALLOW_TOOL_FALLBACK=auto bash scripts/setup-tools.sh` → final lines: `rustc 1.97.0 (2d8144b78 2026-07-07)`, `cargo 1.97.0`, `1.70.1`, `lune 0.10.5`, `Rojo 7.7.0`, `Generated events, services, sides, ...`, `Setup complete.`, `SETUP_EXIT=0`. Full log: `/tmp/setup.log`. Notable sub-results: GitHub release-asset downloads blocked (`SSL_ERROR_SYSCALL` on `release-assets.githubusercontent.com`) → luau-lsp **built from source** (`scripts/build-luau-lsp.py`, cmake+gmake) and Lune/Rojo came from the checksum-verified mirror (`WARNING: exact release binaries unavailable; using checksum-verified source-repository binary mirror (Lune 0.10.5 / Rojo 7.7.0) for local tests only.`); crates.io unreachable → Git-source vendor tree built under `docs/MINT/.cargo/` (`Sandbox source replacement configured (.cargo/vendor + .cargo/config.toml, both gitignored)`).
- **Classification:** environment (toolchain now available; two version fallbacks are documented Mint fallbacks, D003).
- **Test:** the gate (`docs/MINT/scripts/check-all.sh`) re-run below (A6).

### A6. Imported Mint gate — run after setup

- **Claim:** After tool setup (A5) the unchanged Mint gate (`docs/MINT/scripts/check-all.sh`) runs to completion and passes, once two import-layout gaps are closed: (1) `zed_check` needs the Python tree-sitter binding (installed by `scripts/setup-zed-tools.sh`) and the grammar commit named in `zed/extension.toml` fetched into history (D007), and (2) its `fetch` check clones `file://<docs/MINT>` — the import is a subdirectory with squashed history, so that path was not a git repository ("`/home/user/Maple/docs/MINT` does not appear to be a git repository"). D015 closed (2) with a nested repository at `docs/MINT` created by `scripts/prepare-mint-git.sh` (depth-1 fetch of rev `8c1e258f4717be96ec121c0d10c6ecac8ce6d758` from `github.com/I3yne/Mint`; nested `.git` gitignored at the repo root). **Superseded Round 0b (D032):** `zed_check` was changed to fetch the rev into a git-ignored cache (`docs/MINT/tools/zed-mint.git`) and to use the upstream URL for the extension-builder fetch, so the nested repository and its script are gone; verified without a nested `.git`: 16 ok / 4 SKIP / 0 FAIL, exit 0.
- **Evidence:** composed root gate `/tmp/gate.log` (Round 0, 3,977 lines): `19 Zed checks passed; 1 did NOT run (SKIP)` (SKIP passes without `MINT_ZED_REQUIRE_ALL`), zero `FAIL` lines, final line `GATE EXIT=0`. First-failure log: `/tmp/gate-mint-m0.log` line 1569 `FAIL fetch:`. Round 0b B6 may now remove the nested-repo cause (I-11 makes `docs/MINT/` editable) — if it does, this finding stays as the record of why the import originally failed.
- **Classification:** environment (import layout vs Mint's in-repo assumption); fixes logged as D007/D015.

### A7. Lune version caveat

- **Claim:** All headless runs in this round use Lune **0.10.5** (Mint's documented sandbox fallback), not the pinned 0.11.1; luau-lsp is 1.70.1 (exact pin); Rojo 7.7.0 not 7.7.1.
- **Evidence:** `docs/MINT/tools/lune --version` → `lune 0.10.5`; `docs/MINT/tools/luau-lsp --version` → `1.70.1`; `docs/MINT/tools/rojo --version` → `Rojo 7.7.0`; mirror warning quoted in A5.
- **Classification:** environment; recorded so the closeout can label anything version-sensitive "not verified on pinned versions".

## B. Vendored libraries

### B1. `vendor/jecs` identity and license

- **Claim:** The vendored jecs is Wally package `ukendio/jecs` version **1.0.15**, entry module `src/jecs.luau`, and its `LICENSE` file is the **MIT** license.
- **Evidence (source):**
  - `vendor/jecs/wally.toml:1-7` — `name = "ukendio/jecs"`, `version = "1.0.15"`, `license = "MIT"`, `registry = "https://github.com/UpliftGames/wally-index"`, `realm = "shared"`.
  - `vendor/jecs/default.project.json` — tree `$path: src/jecs.luau`.
  - `vendor/jecs/LICENSE:1-3` — `MIT License / Copyright (c) 2024 jecs authors`.
  - `vendor/jecs/package.json` — `"license": "MIT"`, version 1.0.15.
  - **License conflict resolution (per I-07/inputs §7):** the vendored `LICENSE` file wins — it is MIT. (The Apache-2.0 mention in the inputs came from an external docs page, not from this tree.)
- **Layout:** `src/jecs.luau` (8353 lines), `src/jecs.d.ts` (396 lines, roblox-ts types), plus `how_to/`, `modules/`, `test/`, `examples/` (upstream extras, not the package `include` list — `wally.toml` includes only `default.project.json, src, wally.toml, README.md, CHANGELOG.md, LICENSE`).
- **Classification:** fact (by design).
- **Test:** M6 `THIRD_PARTY_NOTICES.md` entry must match this file.

### B2. `vendor/trove` and `vendor/signalplus` use in the Mint import

- **Claim:** Both vendors are used by the Mint runtime, via `runtime/manifest.json` (`vendor/Trove`, `vendor/SignalPlus`) and `crates/mint-core/src/runtime_assets.rs` (SignalPlus `include_str!` at line 26); `runtime/Maid.luau:2-5` is a thin rename-wrapper over Trove.
- **Evidence (source):** grep as above; `vendor/trove/wally.toml` → `sleitnick/trove` (MIT), `vendor/signalplus/wally.toml` → `alexanderlindholt/signalplus` version 3.7.2 (MIT), `vendor/signalplus/LICENSE` → MIT (2025 Alexander Lindholt). Note `vendor/trove/` has no LICENSE file — only `wally.toml` (license = MIT) and `init.luau`; flagged for M6.
- **For Maple:** Maple keeps SignalPlus only if used (I-06); M4 decides the SignalPlus integration; Trove is used by Mint's Maid which Maple does not need unless a runtime module adopts it.
- **Classification:** fact.
- **Test:** M4 module list.

### B3. jecs loads and runs in Lune

- **Claim:** The vendored `vendor/jecs/src/jecs.luau` requires cleanly and runs under Lune 0.10.5.
- **Evidence (run):** every spike script `maple/spike/q*.luau` starts with `require("../../vendor/jecs/src/jecs")` and runs to completion; e.g. `docs/MINT/tools/lune run maple/spike/q01_types.luau` → `Q1 typeof entity: number`, exit 0.
- **Classification:** fact. **Test:** the spike scripts are the covering runs (kept in `maple/spike/`).

## C. jecs questions Q1–Q15

Each finding: claim, evidence (`run:` = executed in this sandbox with `docs/MINT/tools/lune`, `source:` = file:line of the vendored source), classification, covering test (the spike script, kept in `maple/spike/`).

### Q1. Is `EntityId` a plain number?

- **Claim:** Yes. At runtime every jecs id — entity, component, tag, pair — is a plain Luau `number` (i53): `id + generation * ECS_ENTITY_MASK`. The Luau *type* is an opaque brand (`export type Entity<T> = { __T: T }`) plus custom `type function`s (`ecs_entity_t`, `ecs_pair_t`, `ecs_id_t`) that only work under the new Luau type solver.
- **Evidence:** `run:` `q01_types.luau` → `typeof entity: number`, value `274`, `ECS_ID=274, ECS_GENERATION=0`, `pair is number: true`, `e + 1` works. `source:` `vendor/jecs/src/jecs.luau:522-524` (`ECS_COMBINE`), `:67-71` (exported types), `:27,38,56` (`type function` definitions).
- **What a compiler must know:** a `set/get/has/remove` id argument is a number expression; entity and component ids share one id space (components live in ids `< 256`, entities from `world:entity()` start at 256+ — Q8); pairs are numbers `> ECS_PAIR_OFFSET` (observed `> 2^26`).
- **Classification:** fact. **Test:** `maple/spike/q01_types.luau`.

### Q2. Query protocol and stored-table semantics

- **Claim:** `for e, a, b in world:query(A, B) do … end` (or `q:iter()`) yields the entity and the **stored values by reference** for table components — `pos.x += 10` inside the loop mutates the stored value (confirmed `rawequal`). Scalar components are plain values; assigning to the loop variable does not write back (a compiler must rewrite `hp -= 1` to `world:set` — O-03).
- **Evidence:** `run:` `q02_query_iter.luau` → `loop value is stored reference: true`, `after in-loop mutation x = 11`, `scalar after loop-assign (unchanged): 100`, `iter returns entity,value: true true`. `source:` `fetch` returns `column[row]` (`jecs.luau:843-851`); iterators hand those values out (`query_iter_init`/`world_query_iter_next`, `:4840+`).
- **Classification:** fact. **Test:** `maple/spike/q02_query_iter.luau`.

### Q3. `cached`

- **Claim:** `Query:cached()` exists (`Query.cached = query_cached`). Rules observed: (1) caching a query with **no** terms errors — `cannot cache a query without a positive query or with term` (`jecs.luau:5503`); a query whose only terms are `:with` filters **is** cacheable; (2) it can be created with zero entities and zero matching archetypes; (3) it invalidates automatically: archetypes created after the cache are appended and archetypes deleted are removed, via internal observers on `EcsOnArchetypeCreate`/`EcsOnArchetypeDelete` (`jecs.luau:5389-5434`); entities moving in/out of cached queries are seen on the next iteration (counts 1 → 2 → 1 as expected); (4) cached queries expose `has`, `iter`, `archetypes`, `sort`.
- **Evidence:** `run:` `q03_cached.luau`, `q15_followups.luau` case C. `source:` as cited.
- **Safe to create:** any time after the query terms exist (terms may be created later — `df_terms_ensure`); no observed ordering constraint beyond that.
- **Classification:** fact. **Test:** `maple/spike/q03_cached.luau`, `q15_followups.luau`.

### Q4. Query modifiers

- **Claim:** `:with(...)` and `:without(...)` exist and filter correctly; there is **no** `:optional` term and **no** read-only modifier/method (read-only would be a Maple compile-time concept only). Full observed method set: `iter, with, without, archetypes, cached, has, sort, ids` (+ `filter_with`/`filter_without` fields).
- **Evidence:** `run:` `q04_modifiers.luau` → `with/without filter result (expect 1): 1`, `has :optional method: false`, `has :readonly/.read method: false false`, all seven methods present. `source:` `jecs.luau:97-113` (Query type).
- **Classification:** fact. **Test:** `maple/spike/q04_modifiers.luau`.

### Q5. Component hooks

- **Claim:** Two layers exist: (1) **hooks** — one per component per event, registered `world:set(Comp, jecs.OnAdd|OnChange|OnRemove, fn)`; signatures `fn(entity, id, value, oldarchetype)` for add/change, `fn(entity, id, delete)` for remove (`delete=true` iff the entity is being deleted); (2) **signals** — `world:added/changed/removed(Comp, fn)` with any number of listeners, in registration order, each returning an unsubscribe function. `OnChange` fires **only** from an explicit `world:set` of an already-present component (and bulk-set); **in-place mutation of a stored table does NOT fire it** (confirmed: `stored.x = 99` produced no `change` entry). `OnRemove` for an explicit remove observed before the removal (`delete=nil`/`false`), and `delete=true` when the entity is deleted. Structural changes inside `OnRemove` are forbidden (how_to/110) — jecs raises `on_remove must not perform structural changes` in some paths (`jecs.luau:6400`).
- **Evidence:** `run:` `q05_hooks.luau` → `log after add/set/in-place: add:1 change:2`, `in-place mutation fired change hook: false`, signal order `changed-signal:3 second-listener:3`, `OnRemove(delete=nil) OnRemove(delete=true)`. `source:` `world_set` `jecs.luau:6619-6724` (on_change only in the existing-column branch), `world.added/changed/removed` `:6923-7060`, `how_to/110_hooks.luau`, `how_to/111_signals.luau`.
- **Compiler consequence (feeds M2):** `on change` on a table component only fires for explicit `set` rewrites; in-place `pos.x += 1` never fires it.
- **Classification:** fact. **Test:** `maple/spike/q05_hooks.luau`.

### Q6. Pairs and relationships

- **Claim:** `jecs.pair(first, second)` returns a number pair id; wildcard is `jecs.w` (alias of `EcsWildcard`), queryable as `jecs.pair(Rel, jecs.w)`; built-ins: `ChildOf`, `IsA`, `Exclusive`, `OnDelete`/`OnDeleteTarget` with actions `Delete`/`Remove`, `Name`, `Component`, `DontFragment`, `Wildcard`, `OnAdd/OnRemove/OnChange`, `ArchetypeCreate/ArchetypeDelete`, `Rest`. **Exclusive:** adding a second target for an exclusive relation removes the previous pair (verified: old pair `has=false`, `target()` returns the new one). **Target deleted:** default cleanup **removes** the pair from holders; with `(OnDeleteTarget, Delete)` on the relation the holder **entity is deleted** (verified via generation-aware `contains`); built-in **`ChildOf` deletes its children when the parent is deleted** (verified: child `contains=false` after `world:delete(root)`).
- **Evidence:** `run:` `q06_pairs.luau`, `q15_followups.luau` A/A2/A3. `source:` exports `jecs.luau:8250-8287`, exclusive handling in `world_set` (`:6651-6690`), cleanup docs `vendor/jecs/how_to/100_cleanup_traits.luau`.
- **Anomaly resolved:** the first probe used `world:exists` (generation-blind, see Q7) and wrongly concluded `Delete` did not fire; re-probe with `world:contains` shows it does.
- **Classification:** fact. **Test:** `maple/spike/q06_pairs.luau`, `q15_followups.luau`.

### Q7. Entity lifetime

- **Claim:** Ids are recycled with an incrementing generation: after `delete` + `entity()`, the numeric id is reused and `ECS_GENERATION` goes 0 → 1 (observed). Two existence APIs with **different** semantics: `world:contains(e)` is generation-aware (exact handle alive) — `false` for the stale handle; `world:exists(e)` is **generation-blind** (slot occupied) — `true` even for the stale handle (observed both before and after recycling). Deleting an entity removes all its pairs from other entities (default `Remove` cleanup; verified). Stale-handle operations (`set/add/remove/delete/get`) do **not** error — they silently no-op **unless** the id was recycled, in which case `set` via the stale handle **writes into the recycled entity** (observed: `set(stale)` changed the new entity's value). A DEBUG world (`jecs.world(true)`) did not assert on the stale `get` in this version.
- **Evidence:** `run:` `q07_lifetime.luau`, `q15_followups.luau` B (+ `q14_misc.luau` #1). `source:` `ECS_COMBINE`/`ECS_GENERATION_INC` `jecs.luau:522-543`, `world_exists`/`world_contains` `:7857-7875`.
- **What a compiler/runtime must know:** "does this entity exist" for Maple must use **`contains`**, never `exists`; anything that keeps `EntityId`s across frames (event buffers, O-10 client ids) must re-validate generation before use.
- **Classification:** fact (and a footgun). **Test:** `maple/spike/q07_lifetime.luau`, `q15_followups.luau`.

### Q8. Component/tag creation and ids

- **Claim:** `world:component()` allocates sequential ids starting at 1 (observed 1,2,3) in the first 256 ids; `world:entity()` ids start at 274 in a fresh world (after the reserved range) and increase. **Same registration order in two worlds gives the same ids; different order gives different ids** (observed both). Pre-registration without a world: `jecs.component()` + `jecs.meta(id, jecs.Name, "name")`, adopted by the next `jecs.world()` (observed id 1 with name). Consequence for Maple: a generated **registry file** that creates components in a fixed order (or pre-registers with fixed ids) makes ids reproducible across worlds/machines — this is how the "same order in every world" requirement is met.
- **Evidence:** `run:` `q08_component_ids.luau` → `w1 component ids: 1 2 3`, `w2 same order gives same ids: true`, `reordered: A id differs: true`, `preregistered id: 1 named: PreReg`. `source:` `world_component` `jecs.luau:7921+`, `how_to/011_preregistering_components.luau`.
- **Classification:** fact. **Test:** `maple/spike/q08_component_ids.luau`.

### Q9. Multi-term observer (query enter/leave)

- **Claim:** **No public multi-term observer exists.** `world.observer`, `world.observe`, `world.onenter/onleave` are all `nil` (run). The `Observer` type and `EcsOnArchetypeCreate/Delete` events exist only **internally**, populated by `:cached()` (`jecs.luau:5389-5434`); a user cannot register an archetype hook — `world:set(Comp, jecs.ArchetypeCreate, fn)` raises `attempt to modify a readonly table` (`jecs.luau:6716`, observed). Public primitives are the per-component `OnAdd/OnChange/OnRemove` hooks and `world:added/changed/removed` signals.
- **Cheapest correct enter/leave on hooks (prototype in M4):** maintain, per observer query, a set of currently-matching entities; on `added`/`removed` (and pair removals via `removed`) evaluate query membership (the query's `:has`/filters) and fire enter/leave on transitions; on entity delete, the `removed(..., delete=true)` callbacks clear membership. Correctness notes: hooks fire inside world operations (no structural changes inside hooks — use `task.defer` or a command buffer, per `how_to/110_hooks.luau`), and membership must also be seeded for entities that already match when the observer is created.
- **Evidence:** as cited (`run:` `q09_observer.luau`, `q15_followups.luau` F). **Classification:** fact + design sketch. **Test:** M4 observer module tests.

### Q10. Reference semantics of `set`/`get`

- **Claim:** A table passed to `set` is stored **by reference**; `get` returns the **same reference** (`rawequal` true); mutating the `get` result changes the stored value; a later `set` with a new table replaces the reference; scalars are values.
- **Evidence:** `run:` `q10_reference.luau` → all four checks true/expected. `source:` `world_set` writes `column[record.row] = data` (`jecs.luau:6627`).
- **Classification:** fact. **Test:** `maple/spike/q10_reference.luau`.

### Q11. Singletons (resources)

- **Claim:** The documented pattern is the component entity as its own storage: `world:set(GameClock, GameClock, value)` / `world:get(GameClock, GameClock)` (`how_to/005_entity_singletons.luau`); an entity-holding-one-component pattern also works; singleton storage is per world (other world sees `nil`).
- **Evidence:** `run:` `q11_singleton.luau` → `0.5`, `true 3`, `nil`. **Classification:** fact. **Test:** `maple/spike/q11_singleton.luau`.
- **Maple choice (feeds M2/O-06):** generated resource code will use `world:set(ResId, ResId, tbl)` + `world:get(ResId, ResId)` — one id per resource, no extra entity — and `Main.resource(...)` maps to `set` only if absent (creation); the behaviour when the resource already exists is decided with the spec re-base (D018), per O-06 (owner) and draft v2 §2.2.

### Q12. Mutation while iterating

- **Claim — exact observed behaviour (no deferral exists; operations apply immediately):**
  1. `remove` the queried component from the **current** entity mid-loop: all 5 entities visited exactly once, no error (`q12` case1).
  2. `delete` the current entity mid-loop: 4 of 4 visited, no error (case2).
  3. `set` a *different* new component on the current entity: 4 of 4, no error (case3).
  4. Create a **new matching entity** mid-loop: it does **not** join the running loop (3 of 3) (case4).
  5. `set` an existing value on the current entity (same archetype): loop undisturbed (case5).
  6. Cached query + remove-current: 4 of 4 (case6).
  7. **`remove` a *different* (non-current) entity's component mid-loop: unsafe** — observed **4 of 5 visited, one entity visited twice** (`q15_followups.luau` E).
  8. Moving the current entity into a brand-new archetype that still matches the query did **not** double-visit (D: 3 of 3).
- **Evidence:** as cited. **Classification:** fact; case 7 is a real footgun.
- **Design consequence (M2 decision):** Maple's spec supports `e.remove(...)`/`e.delete(...)` of the **current** entity inside its loop (cases 1/2 verified) but documents mutation of *other* entities inside a loop as unsafe; the compiler does not silently reorder or buffer (readable-output rule) — the docs tell users to collect targets and apply after the loop. Recorded as decision D004.
- **Test:** `maple/spike/q12_iter_safety.luau`, `q15_followups.luau`.

### Q13. Luau type story / luau-lsp

- **Claim:** With **luau-lsp 1.70.1** (exact pin) and the new solver flag `--flag:LuauSolverV2=true`, a `--!strict` consumer of jecs analyzes with **zero errors in the consumer file**; without the flag, jecs's `type function` syntax is rejected (`This syntax is not supported` ×3) and 82 TypeErrors appear overall; with the flag, **2 TypeErrors remain — both inside the vendored `vendor/jecs/src/jecs.luau` itself** (lines 7470, 8027), none in generated-style code.
- **Evidence (run):** `luau-lsp analyze maple/spike/q13_strict.luau` → plain exit 1, 82 TypeErrors (vendor only + consumer OK? plain run listed vendor errors; consumer had none); `luau-lsp analyze --flag:LuauSolverV2=true maple/spike/q13_strict.luau` → exit 1, exactly 2 TypeErrors, both `vendor/jecs/src/jecs.luau(...)`, `grep q13_strict` empty. Tool: `docs/MINT/tools/luau-lsp --version` = `1.70.1`.
- **Classification:** fact + environment note (the flag must be part of Maple's `check` story; whether Roblox Studio's analyzer enables the equivalent is **unverified** here).
- **Test:** `maple/spike/q13_strict.luau` + the two commands above (kept as the M3 analysis recipe).

### Q14. Anything else (observed footguns for a compiler author)

- **Claim (each observed in `q14_misc.luau`):** (1) `set/add/remove/delete` on a dead-but-recycled id **silently alias the recycled entity** (`set` stored=false only when the slot is vacant; with recycling it writes through — Q7); on a vacant slot they are silent no-ops, no errors. (2) `get` on a missing component → `nil`. (3) `has` → `false`. (4) Tags: `get` → `nil`, `has` → `true`. (5) `world:clear` keeps the entity, removes all components. (6) `world:cleanup` exists. (7) Queries are re-iterable (two passes, same count). (8) `jecs.version` is **nil** (no version export; version comes from `wally.toml` = 1.0.15). (9) A DEBUG world did not raise on the tested stale `get`; the structural-change-in-OnRemove guard exists (`ON_REMOVE_STRUCTURAL_WARN`) but the tested path did not trip it — **not fully mapped**. (10) `world:each(id)` iterates entities holding an id. (11) `world:query` snapshot semantics: new entities do not join a running loop (Q12.4), so generated loops see a stable entity set per query call.
- **Classification:** facts; (9) partially unknown → listed in BACKLOG as "map every re-entrancy guard".
- **Test:** `maple/spike/q14_misc.luau`.

### Q15. RunService completeness and what Mint already knows

Three parts kept apart, as the plan requires.

#### (a) Mint survey (source citations)

- **Supported `on <event>` surface:** both sides — `Heartbeat`, `PostSimulation`, `PreAnimation`, `PreSimulation`, `Stepped`, plus phases `PreStartup`, `Startup`, `PostStartup`; client — `PreRender`, `RenderStepped`; server — `Shutdown` (`docs/MINT/docs/PROGRESS.md:1863`). Exactly **7 RunService events** exposed; diagnostics `MINT0710` (side mismatch), `MINT0701` (duplicate handler).
- **Data driving it:** `docs/MINT/data/events.json` — 7 `runservice` events with params/sides (provenance: API-Dump snapshot 2026-10-27, `verified: false` there), 4 `phase` entries, and `gated: ["Misprediction","Rollback","RobloxGuiFocusedChanged"]`. Read by `event_kind`/`event_parameter_types` (`docs/MINT/crates/mint-core/src/schedule.rs:20-69`); side rule `event_required_side` (`docs/MINT/crates/mint-core/src/sides.rs:46`, test `:86` for `RenderStepped → Client`).
- **Scheduler/runtime:** one `RunService` connection per event (`docs/MINT/runtime/Scheduler.luau:166,189`), batches sorted by rank then class name (Mint D048-era ordering; `Scheduler.configure` takes a per-side schedule table and the shared selector uses `Services.get("RunService"):IsClient()` — `docs/MINT/docs/DECISIONS.md:116`), `pcall` per instance in debug, batch isolation in release (Mint D047, `DECISIONS.md:282`; test `tests/runtime/scheduler_isolation.test.luau`), startup phases `Mint.runPhases` with per-side order (`DECISIONS.md:128`, `runtime/Mint.luau:403`), Timer/heartbeat timing facts (`DECISIONS.md:208,304-306` — clock-based deadlines, "first ~3 s after Play is unreliable" rule).
- **Tests:** `docs/MINT/tests/runtime/scheduler.luau`, `scheduler_static.test.luau`, `scheduler_isolation.test.luau`, `system_layers.test.luau`; `crates/mint-core/tests/system_build.rs`; gate scripts `scripts/check-r3-system-*.sh`, `scripts/check-scheduler.sh` (`docs/MINT/scripts/check-all.sh:60` region); `bench/studio/scheduler.server.luau` (cited in `DECISIONS.md:153`).
- **Studio verification:** scheduler cost/ordering S04 with real measurements (`DECISIONS.md:153`, `STUDIO_TODO.md:458`); **S03 settled event sides in Studio 0.745.0.7451137** (`STUDIO_TODO.md:423-453` and the table in `docs/MINT/docs/roblox-runservice-events.md`): 5 events connect on both sides with documented arity; `PreRender`/`RenderStepped` client-only (server connect errors); `Misprediction` **cannot connect** (capability `PluginOrOpenCloud`); `Rollback` connects on both sides but **never observed firing**; `RobloxGuiFocusedChanged` not attempted (RobloxScriptSecurity). README's feature/verification table: `docs/MINT/README.md:38-61` (Studio vs Lune-only per feature).
- **Limits/decisions to reuse or avoid:** Mint's ordering (rank + class name) is a *promise* Mint makes — Maple must **not** copy that promise (O-05: no order inside a phase) but may copy the *technique* (sort by a stable key so runs are reproducible). Mint's `Shutdown` is a server `BindToClose` phase, not a RunService event (`events.json` note). Errors/docs: `MINT2001` runtime handler report (`docs/MINT/docs/ERRORS.md:1533`), "a direct yield in a RunService handler may delay dispatch" (`ERRORS.md:529`).

#### (b) Official Roblox documentation (fetched 2026-12-09)

Source: `https://create.roblox.com/docs/reference/engine/classes/RunService.md` (markdown endpoint, fetched in this session; `last_updated: 2026-12-09`). The sandbox cannot open `create.roblox.com` from bash, but the fetch tool retrieved the page — so this part is **verified against the live official page**, not memory.

| # | Event | Side (per official text) | Arguments | Status per official text |
|---|---|---|---|---|
| 1 | `Heartbeat` | both | `deltaTime: double` | current |
| 2 | `PostSimulation` | both | `deltaTimeSim: double` | current |
| 3 | `PreAnimation` | both | `deltaTimeSim: double` | current |
| 4 | `PreSimulation` | both | `deltaTimeSim: double` | current ("replacement for `Stepped`") |
| 5 | `Stepped` | both | `time: double`, `deltaTime: double` | "superseded by `PreSimulation` … for new work" (migration note, not tagged Deprecated) |
| 6 | `PreRender` | **client only** (explicit: "As `PreRender` is client-side…") | `deltaTimeRender: double` | current ("replacement for `RenderStepped`") |
| 7 | `RenderStepped` | client (render-bound; superseded) | `deltaTime: double` | "superseded by `PreRender` … for new work" (migration note) |
| 8 | `Misprediction` | prediction/server-authority; page lists capability `PluginOrOpenCloud` for connecting | `time: double`, `instances: Array`, `stats: Dictionary` | current but **not connectable from ordinary game code** (see Mint Studio S03) |
| 9 | `Rollback` | prediction/server-authority; side not stated on the page | `time: double` | current; Mint Studio: connects both sides, never observed firing |

Related **non-event** scheduling APIs on the page (decided: **not** Maple `schedule` targets): `BindToRenderStep(name, priority: int, fn)` (client; priority ties broken randomly by the engine), `BindToSimulation(fn, frequency?, priority?)`, `BindToAnimation(+Parallel)(fn, frequency?, priority?)` — all fixed-frequency/priority callbacks, and `Run()`/`Pause()`/`Stop()`/`Reset()` (plugin security; `Reset` deprecated). Priority numbers contradict O-05's "no promised order" only if mapped — they are not mapped (decision D005).

#### (c) Reconciliation table (decides `schedule` coverage)

| Event | In Mint? | Tested (Mint)? | Studio-verified (Mint S03)? | In official docs (fetched)? | Deprecated/superseded? | Usable Maple `schedule` target? |
|---|---|---|---|---|---|---|
| `Heartbeat` | yes | yes (scheduler tests, bench) | yes — both sides | yes | no | **yes** (both sides) |
| `PostSimulation` | yes | yes | yes — both sides | yes | no | **yes** (both sides) |
| `PreAnimation` | yes | yes | yes — both sides | yes | no | **yes** (both sides) |
| `PreSimulation` | yes | yes | yes — both sides | yes | no | **yes** (both sides) |
| `Stepped` | yes | yes | yes — both sides | yes | superseded by `PreSimulation` (usable) | **yes** (both sides; doc recommends `PreSimulation`) |
| `PreRender` | yes | yes | yes — **client only** | yes | no | **yes** (client only; server use = compile error) |
| `RenderStepped` | yes | yes | yes — **client only** | yes | superseded by `PreRender` (usable) | **yes** (client only) |
| `Rollback` | **no** (gated) | Mint chose not to | connects both sides, never fired | yes | no | **yes, with caveat** — nameable; handler may never fire; sides allowed both (docs silent, Studio: connects both). Decision **D006** |
| `Misprediction` | no (gated) | Studio: connect **fails** | unusable | yes (needs `PluginOrOpenCloud`) | no | **no** — a `schedule Misprediction` is a compile-time diagnostic (connecting would fail at runtime) |
| `RobloxGuiFocusedChanged` | no (gated) | not attempted | RobloxScriptSecurity | not on the fetched page (in API dump only) | n/a | **no** — security-blocked; compile-time diagnostic |

**Resulting `schedule` rule (M2):** `@schedule` must be able to name the **8 usable events** (the 7 Mint exposes + `Rollback`); side validation: `PreRender`/`RenderStepped` on a server file and the five both-side events are fine anywhere; naming `Misprediction`/`RobloxGuiFocusedChanged` is a compile-time error `MAPLE0502` (event not usable; code from SPEC v1 diagnostics table, renumbered if B2 changes it). Handler arguments follow the official parameter lists above (Mint's `events.json` params match them exactly for the 7 — cross-checked). **Caveat:** `Rollback`'s side is unverified (docs silent; Studio showed connects on both) — recorded as decision D006, listed for owner review.

**Classification of Q15:** fact, with two Maple decisions (D005 priority APIs not mapped, D006 `Rollback` included-with-caveat). **Test:** M3 feature 6 runs one schedule per usable event against a fake RunService in Lune; M4 scheduler tests side checks.

## D. Mint facts for reuse

- **Frame-handler dispatch:** `runtime/Scheduler.luau` — one connection per RunService event (`:166`, `:189`), batches hold instances per class/method, sorted by rank then name (`Scheduler.configure` `:150-157` + `DECISIONS.md:116`), `dispatch` pcall-isolates per instance in debug and per batch in release (`DECISIONS.md:282`, `PROGRESS.md:1007`). Maple reuses the *shape* (one connection per event, batch dispatch) but not the ordering promise (O-05).
- **Startup phases:** `runtime/Mint.luau:403` `Mint.runPhases(warnSeconds, systemLayers?)` — phases run in per-side schedule order, handlers sorted like RunService handlers, errors warned not fatal (`DECISIONS.md:128`). Maple's startup hooks (`PreStartup/Startup/PostStartup/Ready` per O-05) map onto this pattern with file lists from draft v2 §6.2 (`PreStartup { file … }` blocks) and O-05 (the draft is now in the repo as `SPEC_DRAFT_v2.md`, F-02).
- **Project index:** `crates/mint-core/src/project_loader.rs:1` ("Assemble a side-aware project index from parsed sources before code generation"), `project.rs` (`ProjectIndex`), consumed by codegen; **bootstrap scripts** produced in `crates/mint-core/src/build/session.rs` (per-side `MintSchedule.luau` tables + shared selector, `DECISIONS.md:116,128`), runtime assets embedded via `runtime_assets.rs`.
- **Rename-scope counts (M0 D → M5 input), real greps over `docs/MINT/` (the whole Mint import):**

| Area | `.mint` | `mint` (word, case-insensitive) | `MINT` |
|---|---|---|---|
| crates/ | 2125 | 4045 | 1472 |
| tests/ | 441 | 2146 | 243 |
| examples/ | 33 | 185 | 16 |
| bench/ | 0 | 12 | 2 |
| spikes/ | 0 | 12 | 1 |
| runtime/ | 4 | 116 | 22 |
| data/ | 10 | 364 | 205 |
| plugins/ | 0 | 4 | 4 |
| site/ | 317 | 3337 | 1241 |
| extension/ | 165 | 340 | 7 |
| zed/ | 16 | 87 | 2 |
| tree-sitter-mint/ | 1 | 24 | 17 |
| scripts/ | 171 | 1168 | 237 |
| docs/ | 649 | 4941 | 1527 |
| (root files) | 12 | — | — |
| **docs/MINT subtotal** | **3944** | — | — |

  (Counts are occurrence counts, not file counts. **Reconciled Round 0b B5:**
  the canonical rename-size number is **3,968** occurrences of the literal
  `.mint` **repo-wide** — 3,944 in `docs/MINT/` (the table above, rows
  re-summed; the old total `3945` did not equal its own rows) plus 24 in the
  rest of the repository. Method M, stated identically here and in
  `RENAME_PLAN.md`: count the case-sensitive substring `.mint` in every
  tracked/untracked text file (NUL-sniffed binaries skipped), excluding
  `.git/`, `node_modules/`, `docs/MINT/tools/`. The withdrawn `4,986` in
  `RENAME_PLAN.md` came from a wider grep scope. The `mint`/`MINT` columns are
  not re-counted: they size the same rename from the same tree and were not in
  dispute. Round 0b I-11 supersedes the old read-only rule: `docs/MINT/` may now be edited, and every file touched is logged in `DECISIONS.md` — these numbers still just size the future rename.)
- **Imported CI:** see A4; adapted copy at root `.github/workflows/ci.yml` (D001).

## Mint line-correspondence study (B3d, O-12) — `docs/MINT` read-only evidence

**Question:** what exact guarantee does Mint give about emitted line numbers, how does its
codegen achieve it, and what would "the same method" mean for Maple?

**Facts (file:line):**
1. The public guarantee: "generated Luau preserves source line numbers" — declarations may
   span multiple lines wherever Luau allows them (`docs/MINT/docs/LANGUAGE.md:45`).
2. The mechanism is an **edit model with a line-count invariant**: Mint copies the source
   (`codegen.rs:3611`) and applies edits; each edit's replacement must contain **exactly
   the same number of newlines** as the replaced range, else `MINT0101 "compiler edit
   changed source line count" / "report this compiler bug"`
   (`docs/MINT/crates/mint-core/src/codegen.rs:3616-3631`).
3. Same-line rewrites are chosen on purpose: "an insertion at `start` and `end` keeps every
   later line number intact" (`codegen.rs:3385-3386`); multi-line rewrites zip result lines
   onto source lines 1:1 (`push_resolved`, `codegen.rs:71-90`); verbatim text keeps its
   byte mapping (`push_verbatim`, `codegen.rs:63-69`).
4. Generated-only lines go **past the source end**, never interleaved: the source map
   records output lines beyond `line_count` as `generated` entries from `line_count + 1`
   (`crates/mint-core/src/sourcemap.rs:95-100`); matched lines are column deltas
   (`sourcemap.rs:72-80`); special `lines` overrides blame whole generated lines on one
   source line (`sourcemap.rs:11-22`).
5. Public statements of the guarantee: LANGUAGE.md:45; annotation-removal keeps line
   numbers as a recorded decision (`docs/MINT/docs/DECISIONS.md:232`).
6. Pinning: the `MINT0101` invariant trips in Mint's own tests (compiler-bug class),
   sourcemap line mapping is exercised by plugin goldens (DECISIONS.md:232), and `mint
   map` exposes the map format.

**Known limits:** per-file only; class prologues use generated-line overrides rather than
strict identity; the invariant is internal (a violation is a compiler bug, not a user
diagnostic); nothing stops Mint from emitting an unrelated generated file (bootstrap/registry
style) — the guarantee is about files that *rewrite* a source file.

**What Maple takes (O-12, SPEC §1.4):** same contract for rewritten modules — logic lines
keep their numbers; declaration hoisting pads rather than shifts; expansions stay inside
their source span; bootstrap/registry are separate files without an obligation. Checked by
`Harness.checkLines` in the golden harness with a mutation self-test (B3d).

## jecs hook visibility probe (B3c, run evidence)

**Q17 (probe, 2026-12-09):** inside a `world:removed(C, fn)` callback,
`world:has(e, C)` still returns **true** (the removal is committed after the callback);
inside `world:added(C, fn)` it returns **true** (the add is committed before). Consequence:
any re-match performed from a `removed` hook must ignore the term whose removal fired it —
`maple/runtime/observer.luau` does exactly that (`matchesTerms(..., ignore)`), and enters
triggered by an excluded term's removal skip `delete` callbacks. Recorded per O-17.
