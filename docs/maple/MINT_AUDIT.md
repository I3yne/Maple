# Mint audit (Round 0 M1)

Method: every row is classified from the file itself (module docs are quoted from `//!`/header comments — they are Mint's own words), with grep evidence for OOP coupling and Mint's verification status from its own docs (`docs/MINT/README.md:38-61`, `docs/MINT/docs/STUDIO_TODO.md`, `docs/MINT/docs/PROGRESS.md`). **Size estimates are estimates** (line counts from `wc -l`, rounded). Mint is read-only reference: nothing here is edited in Round 0.

OOP-coupling legend: `class` (Mint class syntax / instance classes), `System` (singleton System modules), `inherit` (extends/inheritance), `owned` (owned objects), `interface` (interface files), `component` (Component mixins / component objects). Evidence = case-insensitive word count in the file (`grep -c`), not a judgement of importance.

Classification legend: **keep as is** (tooling that survives the ECS model unchanged) · **adapt** (kept, renamed/re-pointed for Maple) · **replace** (Maple writes its own; Mint's stays only as reference) · **remove later** (belongs to the OOP model; deleted when the rename/cut happens in a later round) · **unknown**.

## 1. Top-level directories

| Path | Purpose (from Mint's own docs) | Classification | OOP coupling (evidence) | Mint verification | Size (estimate) |
|---|---|---|---|---|---|
| `crates/` | Rust workspace: `mint-core` (compiler), `mint-cli` (CLI/LSP), `fake-luau-lsp` (test stand-in) | **adapt** (tool-chain reuse, I-02) | heavy: `emit_classes.rs` class=123, `project_loader.rs` class=272 | gate-tested in CI (fmt/clippy/test) | ~40k lines total (32.9k core + 7.0k cli + 0.7k fake) |
| `runtime/` | Generated-code runtime modules (Scheduler, Object, …) + `manifest.json` | **replace** (Maple runtime is `maple/runtime/`, M4) | `Object.luau` "Base behavior copied into generated class method tables"; `Pool` is class-private | Lune tests + Studio probes (S04, README) | 15 `.luau` modules, ~4–6k lines (est.) |
| `tests/` | `corpus/`, `fixtures/` (30), `runtime/` (17 `.test.luau`), `snapshot/` | **replace selectively** — generic tests inform Maple's harness; OOP-semantic fixtures die with the model | fixtures `inheritance/`, `class-inference/`, `component/`, `r3-system-*`, `r4-interface`, `r4-owned` are OOP; `schedule/`, `startup/`, `tags/`, `data/`, `shapes/` are language-level | every gate script runs them | ~17 runtime tests (22–1686 lines each) + 30 fixture projects |
| `scripts/` | The gate and its checks (82 files) | **adapt** (root Maple gate composes them; see §4) | none directly | part of gate | 82 files |
| `data/` | Generated reference data (`errors.json`, `events.json`, `services.json`, `sides.json`, `roblox-types.json`, …) | **adapt** — `events.json`/`sides.json` are the Q15 source of truth for Maple's `schedule` | `errors.json` codes are MINT*; semantics OOP-heavy | freshness-checked by the gate | ~10 JSON files, few MB (est.) |
| `docs/` (under `docs/MINT/docs/`) | Mint's documents (ARCHITECTURE, DECISIONS, PROGRESS, LANGUAGE, REPLICATION, ERRORS, STUDIO_TODO, …) — 51 `.md` | **keep as is** (read-only reference; cite as "Mint Dnnn") | whole project is OOP-described | n/a | 51 docs |
| `site/` | VitePress docs site (EN+TH) | **remove later** for Maple (Maple site is deferred) | language reference documents classes/Systems | "Docs site" CI job green in run 48403246880 | large (3337 `mint` word hits) |
| `extension/` | VS Code extension (legacy per inputs §6) | **remove later** | `class` in snippets | "Catalog and extension" CI job green | 165 `.mint` hits, npm package |
| `zed/` | Zed extension (own cargo package, wasm) | **remove later** (M5 rename list; not Maple work) | low (87 `mint` hits) | "Zed extension" CI job (fixed in D007) | own crate + tests |
| `tree-sitter-mint/` | Grammar for `.mint` | **remove later** (a Maple grammar is a later round; grammar pinned by `zed/extension.toml` rev) | parser is of Mint syntax | zed checks | grammar + corpus |
| `plugins/` | Two declarative plugins: `component`, `input` | **remove later** (model-specific) | `component` plugin is the Component mixin service | `scripts/check-plugins.sh` in gate | 5 files |
| `examples/` | 8 example projects (arena, basic, combat, explain, packages, plugin, replication-measure, shop) | **replace** (Maple examples come later) | OOP examples | gate `check-examples.sh`, some Studio-verified | 8 projects |
| `bench/` | Explain/features/scheduler benches + `studio/` | **keep as is** (reference for M4 scheduler design; measurements cited in Mint D) | scheduler bench is class-based | Studio-measured (Mint D, S04) | 4 scripts + studio |
| `spikes/` | Mint's own spikes: `analyze/`, `fullmoon/`, `replication/`, `roblox/` (incl. `API-Dump.json`, `RunService.md`) | **keep as is** (Q15 evidence source) | n/a | n/a | incl. API dump |
| `vendor/` (Mint's, i.e. `docs/MINT/vendor/`) | Trove + SignalPlus sources used by the runtime closure | **adapt** (Maple keeps SignalPlus only if M4 uses it — I-06) | none | license files bundled by `runtime_assets.rs:184` | 2 packages |
| `tools/` | Local tool installs (created by setup, gitignored) | environment, not source | n/a | n/a | generated |
| root files | `Cargo.toml/lock`, `rust-toolchain.toml`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `.github/` (Mint's own workflows — see spike A4) | **adapt** (root Maple files added separately; Mint's stay) | `README.md` documents the OOP model | CI jobs of Mint's own repo (not executed here until D001) | — |

## 2. Crate modules (`crates/*/src` — all 88 files)

### 2.1 `crates/fake-luau-lsp` (1 file)

| File | Lines | Purpose (module doc) | Classification | OOP coupling | Verification |
|---|---|---|---|---|---|
| `src/main.rs` | 701 | "A stand-in for luau-lsp (and for `rojo sourcemap`), for the language [server tests]" | **keep as is** | class=1 | gate (cargo tests use it) |

### 2.2 `crates/mint-cli` (23 files)

| File | Lines | Purpose | Classification | OOP coupling (counts) | Verification |
|---|---|---|---|---|---|
| `check.rs` | 788 | `mint check`: build + run luau-lsp, map diagnostics back | **adapt** | class=2, System=2 | gate |
| `cli.rs` | 849 | "The command-line table and the help renderer" | **adapt** (rename commands) | class=1, System=1 | gate |
| `doctor.rs` | 138 | `mint doctor` | **adapt** | component=1 | gate |
| `explain.rs` | 166 | `mint explain <code>` | **adapt** (codes change to MAPLE*) | — | gate |
| `lints.rs` | 189 | `mint lints` registry listing | **adapt** (lint set is an open inputs item) | — | gate |
| `lsp/body.rs` | 1317 | completion inside function bodies | **adapt** (index-driven; model-dependent parts later) | class=2 | gate (lsp_body_real) |
| `lsp/complete.rs` | 318 | completion from Mint's index | **adapt** | class=4, interface=3 | gate |
| `lsp/convert.rs` | 161 | diagnostics → LSP | **keep as is** | — | gate |
| `lsp/features.rs` | 1379 | navigation: symbols, go-to-definition | **replace later** (index model changes) | class=53, interface=7, owned=4 | gate |
| `lsp/hints.rs` | 1255 | inlay hints | **replace later** | class=7 | gate (round15c) |
| `lsp/luau.rs` | 1751 | luau-lsp proxy | **keep as is** | class=9, inherit=2 | gate |
| `lsp/map.rs` | 508 | `.mint` ↔ generated-module positions | **adapt** (`.mple`) | class=15 | gate |
| `lsp/mod.rs` | 75 | `mint lsp` entry | **adapt** | — | gate |
| `lsp/rpc.rs` | 433 | JSON-RPC framing | **keep as is** | class=11 (mostly strings) | gate |
| `lsp/server.rs` | 1694 | the server proper | **keep as is** | — | gate |
| `lsp/text.rs` | 509 | document positions/edits | **keep as is** | — | gate |
| `lsp/trace.rs` | 148 | opt-in server trace | **keep as is** | — | gate |
| `main.rs` | 644 | CLI wiring | **adapt** | class=15, interface=7 | gate |
| `packages.rs` | 1001 | `mint packages` listing/sync CLI | **adapt** (config file name changes: O-09 plain Luau only) | class=3 | gate (packages_rojo_mapping) |
| `rojo_edit.rs` | 1160 | Rojo mapping offering/writing | **keep as is** | class=6 | gate |
| `scaffold.rs` | 1089 | `mint init` scaffolding | **adapt** (templates become `.mple`) | class=3 | gate |
| `setup.rs` | 400 | `mint setup` tool check | **keep as is** | System=2 | run here (A5) |
| `tools.rs` | 474 | tool detection shared by setup/doctor/packages | **keep as is** | System=4 | run here |
| `watch.rs` | 134 | watch mode | **keep as is** | — | gate |

### 2.3 `crates/mint-core` (64 files)

| File | Lines | Purpose (module doc) | Classification | OOP coupling (counts) | Verification |
|---|---|---|---|---|---|
| `lib.rs` | 42 | crate root | **adapt** | low | gate |
| `lexer.rs` | 309 | "Lossless lexical input for Mint's contextual skeleton parser" | **replace** (Maple grammar differs; may inspire) | — | gate |
| `parser.rs` | 975 | "Incremental Mint skeleton parser" | **replace** | class=27, interface=5 | gate |
| `skeleton.rs` | 2338 | "Token-based class skeleton parsing; Luau bodies remain exact source slices" | **replace** | class=28, owned=15, inherit=6 | gate |
| `body/mod.rs` | 300 | body parsing and name resolution | **replace** | class=5 | gate |
| `body/prepass.rs` | 583 | token-level lowering of Mint-only syntax | **replace** | class=1 | gate |
| `body/reactive.rs` | 240 | reactive-assignment instrumentation | **replace** (Maple has its own `on change`) | System=1 | gate |
| `body/replication.rs` | 664 | detection of writes to replicated fields | **adapt** (M2/M4 replication design reuses the idea) | class=3, System=4 | gate |
| `body/spike.rs` | 1812 | "Lossless body wrapper and lexical collector adapted from spikes/fullmoon" | **replace** | class=11 | gate |
| `body/syntax.rs` | 70 | syntax probes from the feasibility spike | **replace** | — | gate |
| `body/type_refs.rs` | 121 | collect type-name references | **adapt** | class=1 | gate |
| `codegen.rs` | 5310 | "A deliberately limited vertical slice for self-contained classes" | **replace** (heart of OOP codegen) | class=192, component=63, interface=17, owned=18 | gate |
| `codegen/component.rs` | 1029 | component descriptor emitter | **remove later** | component=50, class=38 | gate |
| `codegen/system.rs` | 1503 | System module emitter | **remove later** | System=72, class=54 | gate |
| `component.rs` | 975 | "Project-level composition graph … Component mixins" | **remove later** | component=76, owned=6 | gate |
| `interface_file.rs` | 939 | interface signatures as contracts | **remove later** | interface=82, class=34 | gate |
| `owned.rs` | 447 | owned fields and delegated signatures | **remove later** | owned=20, class=36 | gate |
| `project.rs` | 431 | side-aware project index + import-cycle validation | **replace** (Maple needs its own registry index) | class=90, System=7 | gate |
| `project_loader.rs` | 3787 | "Assemble a side-aware project index from parsed sources" | **replace** | class=272, System=75 | gate |
| `registry.rs` | 47 | side-specific class registries | **replace** | class=3 | gate |
| `schedule.rs` | 424 | "Deterministic per-side ordering of RunService and startup handlers" | **adapt** (M4 scheduler borrows sort technique; not the promise — O-05) | class=45 | gate (Q15a) |
| `sides.rs` | 89 | service/event side metadata from the API dump | **keep as is** (feeds Q15) | — | Studio-verified lookups (Mint) |
| `data_file.rs` | 718 | enum/struct file parsing | **adapt** (structs stay: O-01) | — | gate |
| `schema.rs` | 241 | versioned class schema for index/CLI/extension/plugins | **adapt** | class=10, component=9 | gate |
| `salvage.rs` | 844 | lenient schema recovery for editors | **adapt** | class=16 | gate |
| `complete.rs` | 5869 | completion from Mint's own knowledge | **replace later** (semantics are OOP) | class=248, component=57, interface=42 | gate |
| `complete/probe.rs` | 1026 | marked buffer copies for body completion | **replace later** | class=7 | gate |
| `builtins.rs` | 228 | scoped detection of runtime helper references | **adapt** | class=11 | gate |
| `config.rs` | 707 | `mint.config` reader | **adapt** (file name in M5 rename) | class=3 | gate |
| `catalog.rs` | 374 | diagnostic catalog compiled in | **adapt** (codes become MAPLE*) | class=1 | gate (gen-errors) |
| `diagnostics.rs` | 576 | stable source-mapped diagnostics | **keep as is** | class=1 | gate |
| `render.rs` | 670 | human renderer for diagnostics | **keep as is** | class=4 | gate |
| `explain_facts.rs` | 474 | facts a debug class module hands to `Mint/Explain` | **remove later** (per-class debug facts) | class=22, System=6 | gate + Studio (Mint D162) |
| `invariant.rs` | 72 | the one place the compiler may panic | **keep as is** | — | gate |
| `lints.rs` | 1135 | lint registry and levels | **adapt** (inputs item: which lints to keep) | class=8 | gate |
| `memo.rs` | 282 | what a long-lived `Session` remembers | **keep as is** | class=13 | gate |
| `paths.rs` | 328 | human-readable filesystem paths | **keep as is** | — | gate |
| `remote.rs` | 1139 | `@remote` typed calls | **adapt** (O-10 validation design) | class=35 | gate + Lune |
| `remote_backend.rs` | 880 | RemoteEvent backend: validators, facades | **adapt** | class=66 | gate + Lune |
| `replication.rs` | 1019 | `@replicated` server-authoritative fields | **adapt** (M4 `REPLICATION_DESIGN.md` starts here) | class=116, System=10 | gate + Lune + Studio partial |
| `rojo.rs` | 398 | resolve generated modules through the Rojo project | **keep as is** | — | gate |
| `runtime_assets.rs` | 342 | runtime dependency closure bundled into the compiler | **adapt** (closure becomes Maple runtime) | class=1 | gate |
| `storage.rs` | 228 | compiler-owned manifest, stale cleanup, artifacts | **keep as is** | — | gate |
| `sourcemap.rs` | 284 | generated→source locations | **keep as is** | class=12 | gate |
| `build/mod.rs` | 727 | stage orchestration (10 stages, doc lines 10–20) | **adapt** (stage list re-pointed to Maple front end) | class=34, component=23 | gate |
| `build/session.rs` | 1369 | long-lived project session | **adapt** | class=34 | gate |
| `build/discover.rs` | 224 | stage: discover and index | **adapt** | class=5 | gate |
| `build/validate.rs` | 1343 | stage: validation (tags, parents, component init, packages) | **replace** (checks are OOP) | class=73, component=14, owned=11 | gate |
| `build/remote_ir.rs` | 187 | stage: `@remote` IR | **adapt** | class=4 | gate |
| `build/replication_ir.rs` | 132 | stage: `@replicated` IR | **adapt** | class=10 | gate |
| `build/emit_classes.rs` | 1233 | stage: emit classes | **remove later** | class=123, interface=24, component=23 | gate |
| `build/emit_project.rs` | 680 | stage: emit project modules (registry, bootstrap) | **adapt** (bootstrap/registry pattern reused) | class=53, System=28 | gate + Studio (Mint) |
| `build/persist.rs` | 143 | stage: write to disk | **keep as is** | System=3 | gate |
| `packages/mod.rs` | 37 | "Packages from a package manager, behind one boundary" | **adapt** | low | gate |
| `packages/folders.rs` | 36 | package folder names, declared once | **keep as is** | — | gate |
| `packages/mapping.rs` | 1161 | `mint-packages.json` model/reader/writer | **adapt** (name changes in M5) | class=17 | gate |
| `packages/scan.rs` | 505 | data-loss scan of package folders | **keep as is** | — | gate |
| `packages/source.rs` | 166 | package-source boundary | **keep as is** | interface=1 | gate |
| `packages/sync.rs` | 504 | sync engine | **keep as is** | class=1 | gate |
| `packages/toml.rs` | 628 | strict minimal TOML reader for `wally.toml` | **keep as is** | — | gate |
| `packages/wally.rs` | 459 | package folders ⇄ Rojo mapping gaps | **keep as is** | component=15 (string hits) | gate |
| `plugins/mod.rs` | 977 | declarative plugins: config, dependency validation, safe templates | **adapt** (plugin system survives; plugins are OOP-specific) | class=45 | gate (`check-plugins.sh`) |
| `plugins/template.rs` | 187 | deterministic non-executable template language | **keep as is** | class=7 | gate |

## 3. Runtime modules (`runtime/*.luau`, 15 + `manifest.json`)

| Module | Purpose (header) | Classification | OOP coupling | Verification |
|---|---|---|---|---|
| `Scheduler.luau` | one RunService connection per event; per-class arrays sorted outside dispatch | **adapt → `maple/runtime/scheduler`** (M4; ordering promise dropped per O-05) | per-class batches | Lune tests + Studio S04 |
| `Mint.luau` | runtime facade; `runPhases` startup | **replace** (Maple startup hooks) | phases of classes | Lune + Studio |
| `Object.luau` | "Base behavior copied into generated class method tables" | **remove later** | class base (`Destroy`, `HasTag`) | Lune |
| `Pool.luau` | class-private free list | **remove later** (unless Maple adopts pooling later) | class-private | Lune |
| `Binding.luau` | one view per replica and registration | **adapt** (replication design input) | replicas of classes | Lune |
| `Net.luau` | `.remoteevent` transport for `@remote` | **adapt** (transport-agnostic design required by O-10) | remote of classes | Lune + Studio |
| `Replication.luau` | server-authoritative `@replicated` fields | **adapt** (M4 design doc) | replicated System fields | Lune + Studio partial |
| `Explain.luau` | VM error → report with `.mint` place and causes | **remove later** (per-class facts) | debug class facts | Lune + Studio |
| `Services.luau` | centralized service access, mock seam | **keep as is / adapt** (fake RunService in M3 uses the same idea) | — | Lune |
| `Signal.luau` | SignalPlus wrapper | **adapt if M4 uses SignalPlus** (I-06) | — | Lune |
| `Maid.luau` | Trove wrapper (renamed) | **remove later** unless adopted | — | Lune |
| `Timer.luau` | clock-based timers on one lazy Heartbeat | **keep as is** (candidate for Maple runtime) | — | Lune tests + Studio S19 |
| `Spring.luau` | damped spring math | **keep as is** | — | Lune |
| `TweenHelper.luau` | TweenService helper | **keep as is** | — | Lune |
| `TableUtil.luau` | table helpers | **keep as is** | — | Lune |
| `manifest.json` | runtime closure list for the compiler | **adapt** (closure becomes Maple's) | names `vendor/Trove`, `vendor/SignalPlus` | gate freshness |

## 4. Scripts (`scripts/`, 82 files)

All are **adapt** (they keep running against the Mint subtree) or **keep as is**; none are Maple-owned yet except the root gate that composes them (D002).

- **The gate:** `check-all.sh` (entry), `check-env.sh`, `mint-bin.sh`/`mint_bin.py` (binary resolution — note: Mint's script resolves sibling paths relative to its own location, see spike A6 note), `check-mint-bin.sh`.
- **Feature checks (each pins one behaviour):** `check-bench-paths`, `check-builtins-{e2e,runtime}`, `check-component`, `check-data`, `check-examples`, `check-input`, `check-lifecycle`, `check-plugins`, `check-pool`, `check-probe-{protocol,settle}`, `check-r3-{arena,component-descriptors,component-runtime,component-spike,singleton-runtime,singleton-server,static-scheduler,system-basic-build,system-bootstrap,system-cycle,system-emitter,system-golden,system-layers,system-phase,system-report,system-shutdown}`, `check-r4-{interface,owned}`, `check-r5-binding`, `check-r6-measure`, `check-r7-narrowing`, `check-r8-arena`, `check-r9-{arena-probe,entry,errors,lints,studio}`, `check-replica-facade`, `check-replication`, `check-rojo-{probe,project}`, `check-schedule-e2e`, `check-scheduler`, `check-session`, `check-signals`, `check-site`, `check-slice`, `check-snapshot`, `check-startup`, `check-tags`.
- **Generators/freshness:** `gen-data.py`, `gen-errors.py`, `gen-extension-grammar.py`, `check-panic-allowlist.py`, `mint-snapshot.py`.
- **Site:** `site_check.py`, `site_firstrun.py`, `site_gen.py`, `site_i18n.py`, `site_keywords_check.py`, `site_lib.py`, `site_selftest.py`, `site_snippets.py`.
- **Zed:** `zed_check.py`, `zed-sitting.py`, `setup-zed-tools.sh` (+ `build-luau-lsp.py`, `setup-tools.sh`, `bootstrap-offline.py` tooling; `luau-lsp-ask.py`, `measure-analyzer.sh`, `bench-explain.sh`, `control_replica_facade.py` helpers).

**OOP-encoding checks (die in Round 1):** `check-r4-interface`, `check-r4-owned`, most `check-r3-system-*` (System model), `check-component`, `check-pool`, `check-r5-binding` (class binding), `check-r7-narrowing` (class narrowing). **Generic checks to keep:** `check-schedule-e2e`, `check-startup`, `check-tags`, `check-slice`, `check-snapshot`, `check-scheduler` (adaptable), `check-rojo-*`, `check-data`, `check-site` (site dies later), probe/lint checks as needed.

## 5. Document groups (`docs/MINT/`)

| Group | Files | Classification | Notes |
|---|---|---|---|
| Design record | `ARCHITECTURE.md`, `MINT_IMPLEMENTATION_PLAN.md`, `DECISIONS.md` (D001…), `PROGRESS.md`/`PROGRESS_ARCHIVE.md` | **keep as is** (cite "Mint Dnnn") | pipeline + stage-continue table quoted in §6 |
| Language/reference | `LANGUAGE.md`, `LINTS.md`, `ERRORS.md`, `LSP.md`, `LSP_DIRECTION.md`, `REPLICATION.md`, `REPLICATION_NEXT.md`, `REPLICATION_R2.md`, `MINT_REPLICATION_PLAN*.md` | **keep as is** | `REPLICATION.md` is the security-checklist source for O-10 (M4) |
| Round plans/inputs | `MINT_ROUND*_PLAN.md`, `ROUND14_*`, `ROUND15_*`, `PACKAGES_SPIKE.md`, `PLUGIN_*`, `parser-gaps.md`, `feasibility-report.md`, `roblox-runservice-events.md` | **keep as is** | `roblox-runservice-events.md` + `feasibility-report.md` are Q15 evidence |
| Owner checks | `STUDIO_TODO.md`, `SITE_TODO.md`, `WINDOWS.md`, `ZED.md`, `SITE_THAI_REVIEW.md`, `PANIC_ALLOWLIST.md`, `CLI_BEHAVIOUR_BEFORE.md`, `GETTING_STARTED.md`, `MINT_DOCS_SITE_PLAN.md` | **keep as is** | S03/S04/S19 rows cited in spike |
| Site pages | `site/pages/**` (EN+TH) | **remove later** for Maple | generated reference has a `--check` mode in the gate |
| Root docs | `README.md`, `THIRD_PARTY_NOTICES.md`, `LICENSE` | **keep as is** (Maple gets its own notices file, M6) | README pins tool versions (Q: A1) |

## 6. Compiler pipeline (from `crates/mint-core/src/build/mod.rs:10-20` and `docs/MINT/docs/ARCHITECTURE.md`)

Stage order: 1 `validate::paths` → 2 `discover` (read/parse/index, `mint-packages.json`) → 3 `remote_ir` → 4 `replication_ir::collect` → 5 `validate::replicated_writes` → 6 `replication_ir::commit` → 7 `validate::project` → 8 `emit_classes` (schedule, runtime assets, per-class emission) → 9 `emit_project` (registry, binding loader, bootstrap, facades) → 10 `persist`. Diagnostics: every independent error collected per stage ("Stage-continue table" in Mint's `PROGRESS.md`; `ARCHITECTURE.md` §Errors).

**Where a Maple front end plugs in:** stages 1–2 are the front end (config, discovery, parsing, indexing). Maple replaces the *parsing/indexing* inside `discover` (`lexer.rs`, `parser.rs`, `skeleton.rs`, `body/*`, `project_loader.rs`) with `.mple` parsing + ECS indexing; stages 3–7 are re-pointed to Maple's constructs (`@remote`/`@replicated` survive as designs, `validate::project`'s tag/parent/component checks become struct/world/phase checks); stage 8 `emit_classes`/`codegen*` is replaced by Maple codegen (golden files in M3 define its output); stage 9 `emit_project` (registry + bootstrap emission) and stage 10 `persist` are **reused nearly as-is** — Maple's generated registry layout (M2) rides the same path. Tooling outside the pipeline (LSP, packages, Rojo, check, storage, diagnostics) is reused through `build/session.rs`, which is the entry point "for anything that checks a project".

## 7. Tests: OOP-semantic vs generic

**Encode OOP semantics (deleted or rewritten in Round 1):** fixtures `inheritance/`, `class-inference/`, `component/`, `interface*`, `owned` (`r4-owned-golden`), `r3-system-*` (7 fixtures), `r5-binding-golden`, `r7-narrowing-golden`, `class-inference`, `pool/`, `shapes/` (partly), `plugins/` (component plugin), plus `runtime/core.test.luau` (class object model), `pool.test.luau`, `system_layers/phase/shutdown` tests, `explain.test.luau`. Evidence: fixture paths above + `grep -rl 'System\b' tests/fixtures --include='*.mint'` → 11 files.

**Generic (keep or re-point):** `schedule/` (ordering), `startup/`, `tags/`, `data/`, `signals/`, `slice/`, `snapshot/`, `rojo-project/`, `packages/`, `input/`, `r9-entry/`, `r9-lints/`, `r9-errors/`, `builtins/`, `lifecycle/`; runtime `scheduler*.test.luau`, `timer_*.test.luau`, `entry_points.test.luau`, `net/replication` (until the transport decision), `input_actions.test.luau`.

## 8. Plugin system (from the code)

`crates/mint-core/src/plugins/mod.rs` (doc: "Declarative plugins: configuration, dependency validation, and safe templates") + `plugins/template.rs` ("Small, deterministic, non-executable schema template language") + the two shipped plugins under `plugins/` (`component/`, `input/`: each has `plugin.config`, a `.luau` service, and a `register.luau.template`). Shape: a plugin is declared in `plugin.config`, validated for dependencies, and contributes **templates** (declarative schema text, never executed) plus runtime service files that are copied through the runtime-asset closure. Plugins run in the build's discover/emit stages (`build/mod.rs` mentions "Plugins contribute validated declarations and templates" via `ARCHITECTURE.md` §Pipeline 1). Gate: `scripts/check-plugins.sh`. **Maple decision (recorded):** the plugin mechanism is kept in the audit as *adapt* — Round 0 does not select plugins; the component plugin is `remove later` because it emits Component-mixin code.

## 9. Cut list (proposal for Round 1+) and Round 1 start list

**Cut list (in order, each with the reason):**
1. OOP semantic core: `codegen.rs`, `codegen/system.rs`, `codegen/component.rs`, `component.rs`, `interface_file.rs`, `owned.rs`, `explain_facts.rs` — they exist to emit class/System/mixin/interface code (module docs, §2.3 counts).
2. OOP index/loader: `project_loader.rs` (class=272), `project.rs` index semantics, `registry.rs` class registries — replaced by Maple's world/component registry (M2).
3. OOP validation: `build/validate.rs` checks for tags/parents/component init (adapted, not deleted wholesale).
4. Runtime: `Object.luau`, `Pool.luau`, `Explain.luau`, `Maid.luau` (+ `vendor/trove` if unused) — class model artifacts.
5. Fixtures/tests listed in §7 OOP row; scripts `check-r4-*`, `check-component`, `check-pool`, most `check-r3-system-*`.
6. Editor/site surfaces: `site/`, `extension/`, `zed/`, `tree-sitter-mint/`, `plugins/component` — after the rename (M5) decides their fate.

**Round 1 start list (what Maple begins from):**
- `build/session.rs`, `build/discover.rs`, `build/persist.rs`, `build/emit_project.rs` (registry/bootstrap pattern), `build/mod.rs` stage orchestration.
- Front-end scaffolding to *replace*: `lexer.rs`, `parser.rs`, `skeleton.rs`, `body/*` — kept in tree as reference while Maple's own parser is written (Round 1's compiler is out of scope for Round 0).
- Diagnostics/tooling: `diagnostics.rs`, `render.rs`, `catalog.rs` (re-coded), `config.rs`, `paths.rs`, `invariant.rs`, `storage.rs`, `sourcemap.rs`, `rojo.rs`, `packages/*` (minus config name), `lsp/*` (minus model-specific features), `check.rs`, `cli.rs` shell.
- Data: `data/events.json`, `data/sides.json`, `data/services.json` (Q15/side validation), `data/roblox-types.json`.
- Runtime ideas: `Scheduler.luau` (shape), `Timer.luau`, `Services.luau` (fake-service seam), SignalPlus if M4 adopts it.
