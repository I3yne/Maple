# ROUND_SUMMARY.md — generated; do not edit by hand

Produced by `scripts/gen-round-summary.sh` from `docs/maple/DECISIONS.md`
(ROUND1_PLAN rule 4). F-03: chat summaries are not authoritative — this
file and `DECISIONS.md` are. The gate fails if this file is stale or if it
mentions a decision id or title that `DECISIONS.md` does not have.
Regenerate after every new decision: `scripts/gen-round-summary.sh`.

## Decisions ranked by importance to the owner

### high

- **D050 — Generated boot passes `side`, `collectionService` and every registry export to `Gen.build`** (no syntax change): The boot module now builds `local opts = { side = "...", collectionService = game:GetService("CollectionService") }`, copies each `Registry.register()` export (components, worlds) into `opts`, and calls `Gen.build(world, runService, opts)`.
- **D049 — Roblox target rewrites the copied runtime/vendor file-path requires at build time; repository sources stay Lune-shaped** (no syntax change): On the Roblox target, after the D042 layout is written, `rewrite_output_requires` (in `crates/maple-cli/src/build.rs`) walks every `.luau` in the output and replaces file-path `require("...")` literals — the three in the shipped runtime (`Signal.luau` → SignalPlus, `binding.luau`/`observer.luau` → jecs) — with the instance expression the Rojo map resolves for that pair.
- **D048 — `maple build` defaults to the Roblox target: instance requires through the input's Rojo project; `--target lune` keeps the file-path output** (changes syntax): O-23 implemented.
- **D044 — Signals ship with Mint's Signal runtime and vendored SignalPlus (N9/O-20)** (no syntax change): `signal Name(params)` (already parsed, SPEC §16) now emits: a module-scope `local Signal = require("<runtime>/Signal")`, a build-local `local Name = Signal.new()` per declaration, and a bundle key `signals = { Name = Name }`; `Name:Fire(...)` / `Name:Connect(fn)` pass through unchanged (SPEC §7.4).
- **D040 — Emitter line model: scaffolding placement, spill rules, source-map shape (2026-12-09, R1-M4)** (no syntax change): the emitter's line model (O-12), where generated scaffolding goes, and the source-map format.
- **D035 — Query loop binding rule (O-21, run-verified against vendored jecs) (2026-12-09, R1-M0(c))** (no syntax change): the loop-variable rule written into SPEC §4.4: after `e`, one variable per data-carrying term in written order — required/read-only value components from the iteration slot; optional terms from a separate `world:get` (D011, not in the query); a wildcard pair binds the pair's **value** when the relation is declared valued and otherwise the **target** via `world:target(e, Rel)`.
- **D025 — Sides of the `@world` and `@schedule` files (2026-12-10, B2)** (changes syntax): both files are inherently `@shared`: they must **not** carry a side marker (`MAPLE0508` if they do).
- **D024 — `signal` borrows Mint's runtime; keyword lands in Round 1 (2026-12-10, B2)** (changes syntax): the draft's §7.4 "borrow Mint's signal" means: Maple's `signal` declarations compile to Mint's `runtime/Signal.luau` (+ its vendored SignalPlus), copied into `maple/runtime/` when the keyword is implemented (Round 1).
- **D021 — `on change` drops the `old` parameter (2026-12-10, B2)** (changes syntax): signature is `on change Health(e, new)` — two parameters.
- **D020 — Round 1 meaning of `in <World>` and world-qualified queries (2026-12-10, B2)** (changes syntax): `in <World>` (entity statements) and world-qualified queries/calls (`Lobby query {…}`, `Lobby.set(…)`) **compile only when the name is the default world** (a no-op qualification); any other world name is compile error `MAPLE0509 multi-world deferred`.
- **D018 — SPEC re-based on the real draft (2026-12-10, B2)** (changes syntax): `docs/maple/SPEC.md` is rewritten on `SPEC_DRAFT_v2.md` (the owner's syntax source, F-02).
- **D012 — Side declaration is a file attribute (2026-12-09, M2)** (changes syntax): The plan requires side-sensitive diagnostics but the draft (absent) defined no side spelling.
- **D008 — Struct/entity name matching and annotation checks (2026-12-09, M2, O-01)** (changes syntax): How does `entity slime { … }` find its struct, and does `local e: Slime = entity { … }` check anything?

### medium

- **D051 — Rojo tool lookup in tests follows the D046 order under `MAPLE_ROJO`** (no syntax change): The `rojo build` leg of `tests/roblox_target.rs` looks the tool up as `$MAPLE_ROJO`, then `PATH`, then `docs/MINT/tools/rojo` — the D046 order and policy verbatim (loud `SKIP-NOTE` naming the flag by default, hard failure under `MAPLE_REQUIRE_TOOLS=1`, which the gate sets).
- **D047 — Gate hardening: --locked cargo, stated+checked tool versions, post-gate tracked-tree cleanliness** (no syntax change): Three additions to `scripts/check-all.sh`, each with a mutation selftest: (1) `cargo build`/`cargo test` now run with **`--locked`** (and `selftest-cargo-gate.sh` mirrors the flag on this workspace), so a stale `Cargo.lock` fails the gate instead of being silently rewritten — the other half of the owner's dirty-` M Cargo.lock` evidence; the lock is committed up to date (the owner's cargo 1.100.0 resolution, `d04401c`).
- **D046 — External-tool lookup in tests: env var, then PATH, then local paths; skip with a loud note unless MAPLE_REQUIRE_TOOLS=1** (no syntax change): Fixes the root cause of the Round 1 owner gate failure (`emit_all_goldens_and_check_lines` panicked on a hardcoded `root.join("docs/MINT/tools/lune")` while the owner's lune 0.11.1 lives on PATH via `~/.rokit`).
- **D045 — M8 example: `@collection` renamed tags bind the Roblox name; observe statement bodies span their source lines; decl-only projects still open `Gen.build`** (no syntax change): Three codegen corrections surfaced by building `examples/first-game` with the real CLI: 1.
- **D043 — R1-M6 ships build/check/init/map/explain; doctor and watch are cut** (no syntax change): The M6 CLI delivers `maple build` (D042 layout: `<out>/maple/{gen,registry,boot-*}.luau`, `<out>/maple/runtime/*`, `<out>/vendor/jecs/*`, plus `gen.luau.map.json`), `maple check` (one analyze pass over all `-- ==== FILE:` chunks + a generated-code pass that runs `luau-lsp analyze` on the emitted `gen.luau` and maps every diagnostic back to its source line under O-12 — Q13; skipped with a note when `luau-lsp` is absent, which is the CI gate's situation), `maple init` (starter `main.mple` with `@schedule` + `on Update()`), `maple map <gen.luau.map.json> <line>` (identity under O-12, `rewritten` flag from `remap`, generated lines report `mapTo`), and the existing `maple explain`.
- **D042 — Build output layout and per-side boot modules (2026-12-09, R1-M4)** (no syntax change): the shape `maple build` (M6) writes, and the entry-point modules.
- **D041 — Runtime assets bundled into the compiler (Mint's `runtime_assets.rs` pattern) (2026-12-09, R1-M4)** (no syntax change): runtime assets ship the way Mint's do (F-04): `maple-core/src/runtime_assets.rs` bakes `maple/runtime/{scheduler, events,binding,observer}.luau`, `maple/runtime/tests/*`, and `vendor/jecs/src/jecs` into the compiler with `include_str!`, behind a `manifest.json` with a dependency closure (`collect(names) -> Vec<(path, bytes)>`), normalised to LF, written into the build output by `maple build` (M6) and by the M4 codegen tests.
- **D039 — Parser construction: contextual dispatch, `!` lexing, list separation (2026-12-09, R1-M2)** (no syntax change): three implementation choices for the §16 parser.
- **D038 — Maple's diagnostic code blocks and the seeded catalog (2026-12-09, R1-M2)** (no syntax change): Maple's code space is `MAPLE####` (O-13) with two blocks live from day one: **`MAPLE01xx` syntax** — `MAPLE0004` nesting/length guard, `MAPLE0101` invalid token (the lexer), `MAPLE0102` unexpected token (the parser) — and **`MAPLE05xx` semantics** exactly as SPEC §13 defines them (`0501`–`0515`).
- **D037 — M1 workspace: incremental copy strategy, offline vendor reuse, no toolchain pin (2026-12-09, R1-M1)** (no syntax change): three linked M1 choices: (1) the crates are filled **milestone by milestone** — M1 lands the workspace shell (`maple-core` lib constant, `maple-cli` binary `maple` with `--version`/`--help`) and each later milestone copies the Mint `keep`/`adapt` modules it needs, renamed as they come in; (2) offline builds reuse **Mint's vendor tree** through a git-ignored root `.cargo/config.toml` that the gate creates when `docs/MINT/.cargo/vendor` exists (CI has network and never creates it); (3) **no root `rust-toolchain.toml`** — the sandbox has plain cargo 1.97.0 (no rustup, so a pin would be ignored locally and only affect CI); the pin can be added when CI shows it matters.
- **D034 — O-18 implementation: same-name Maple tag, untag removes it, `Destroying` despawns (2026-12-09, R1-M0(c))** (no syntax change): three linked rules implementing owner decision O-18: (1) `@collection tag X` — the identifier is also the Maple tag component (set on the entity when the Roblox tag is gained, removed when it is lost); (2) a genuine untag removes that component and the entity **survives** (keeping `InstanceRef`; re-tag reuses the same entity per O-07); (3) the entity is **despawned only when the Instance is destroyed**, detected by connecting `Instance.Destroying` once per bound instance — the `GetInstanceRemovedSignal` callback checks `inst:IsDescendantOf(game)` and removes the component only when the instance is still in the DataModel, so a plain unparent changes nothing.
- **D031 — Lifecycle emission shape, despawn rewrite, two observers (B3c)** (no syntax change): (a) `on construct/destroy Entity` compile to **module-local listener tables** inside the generated build — construct fires after the compiled `entity { … }` body is composed, destroy immediately before the explicit despawn; (b) `e.despawn()` / `Main.despawn(e)` rewrite to `world:delete(e)` (jecs 1.0.15 has no `despawn` — run); (c) two `observe` statements compile to **two** runtime observers (no merging in Round 0).
- **D030 — Observer `excluded` option and the stale-`has` fact (B3c)** (no syntax change): `maple/runtime/observer.luau` gained `options.excluded` (draft `observe … { A, !B }`, O-14a), and re-matches triggered from an excluded term's removal **ignore the term being removed** (`matchesTerms(..., ignore)`), skipping `delete` callbacks.
- **D028 — Startup file-list entries are unique file stems (2026-12-10, B2)** (changes syntax): entries in `PreStartup { … }` (and the other startup phases' blocks) are bare file **stems** (filename without `.mple`), as the draft's `file_name` example shows.
- **D027 — `service` list separators (2026-12-10, B2)** (changes syntax): both forms parse: `service Players ReplicatedStorage` (draft §8.3, whitespace-separated) and `service Players, RunService` / `service { Players, RunService, }` (Mint's documented forms, LANGUAGE.md:7).
- **D026 — No `Shutdown` phase in Round 1 (2026-12-10, B2)** (changes syntax): the draft (§9) leaves it to the agent whether to add Mint's server `Shutdown` phase (bound to `BindToClose`).
- **D023 — In-place mutation warning (2026-12-10, B2)** (no syntax change): keep v1's `MAPLE0510` as a **warning**: a table-field assignment (`pos.x += 1`) to a binding that came from a query term of a component that has an `on change` hook for it (syntactic best effort) warns that the hook will not fire.
- **D022 — Coverage of `on construct Entity(e)` / `on destroy Entity(e)` (2026-12-10, B2)** (no syntax change): `construct` fires for entities created by compiled Maple `entity {…}` statements (codegen calls a runtime helper immediately after the spawn).
- **D019 — `Main.resource` on an already-existing resource (2026-12-10, B2)** (no syntax change): creating a resource that already exists is a **programming error**: debug build asserts with a clear message; release build is a no-op (keeps the old value).
- **D016 — RENAME_PLAN proposals are provisional (2026-12-09, M5)** (changes syntax): what to call everything after the fork (crates, env vars, config file, diagnostics).
- **D013 — Event audiences for `emit … to/except` (2026-12-09, M2)** (changes syntax): The plan quotes `emit ...
- **D011 — Optional query terms are implemented with `get`, not a jecs modifier (2026-12-09, M2, Q4)** (no syntax change): The grammar has `?T` (O-04 lists `?` as a prefix) but jecs has no optional term (Q4 run).
- **D006 — `Rollback` is a usable `schedule` target, `Misprediction` and `RobloxGuiFocusedChanged` are not (2026-12-09, M0 Q15c)** (changes syntax): Mint permanently gates all three (`data/events.json` `gated` list); the owner requires `schedule` to cover every **usable** RunService event.
- **D004 — Structural mutation inside query loops (2026-12-09, M0 Q12)** (no syntax change): The draft pattern `e.remove(Burning)` inside a `for e in query` loop — what does the language promise?
- **D002 — Gate location and composition (2026-12-09, M0)** (no syntax change): The plan names the gate `scripts/check-all.sh` "it exists from Mint", but the Mint import lives entirely under `docs/MINT/`, so Mint's gate is `docs/MINT/scripts/check-all.sh` and there is no root `scripts/`.
- **D001 — CI workflows for this repository (2026-12-09, M0)** (no syntax change): Mint's workflows ship at `docs/MINT/.github/workflows/{ci.yml,site.yml}`; GitHub only executes workflows from the repository-root `.github/workflows/`, and the repo has had **0** workflow runs (`gh api …/actions/runs` → `total_count: 0`).

### low

- **D036 — Golden 16 gains the keyword term forms; §16 grammar gains keyword prefixes (2026-12-09, R1-M0(e))** (no syntax change): golden `16-query-ops` now exercises `read`, `const`, `without`, `with` and `?` (the draft §4.2 keyword/alias forms) in two extra loops, and SPEC §16's `Term` rule gains `PrefKw = "read" | "const" | "without" | "with"` as contextual keywords that exist only inside a query body.
- **D033 — Windows flake: quiescence wait added to the watch test (B6e, D017 follow-up)** (no syntax change): `docs/MINT/crates/mint-cli/tests/strict_luaurc.rs` (`watch_brings_the_file_back_on_the_next_rebuild`) now waits for the initial build to go **quiescent** (output content stable across two reads 250 ms apart) before deleting `out/.luaurc`, instead of deleting as soon as the file first exists.
- **D032 — Mint-git cause removed: zed_check patched, prepare-mint-git.sh deleted (B6)** (no syntax change): `docs/MINT/scripts/zed_check.py` now works without a nested `.git` at `docs/MINT`: the `rev` check resolves the pinned grammar commit through the working tree when it is a real Mint clone, otherwise through a bare cache at `docs/MINT/tools/zed-mint.git` (git-ignored) fetched depth-1 from `https://github.com/I3yne/Mint`; the `fetch` check uses `ROOT.as_uri()` when `docs/MINT/.git` exists and `REPOSITORY_URL` otherwise (the same remote Zed itself uses).
- **D029 — Golden input/expected file conventions (B3)** (no syntax change): Two format conventions for the goldens: (1) an `input.mple` may contain more than one draft file, separated by `-- ==== FILE: <name> (kind) ====` headers, so one evidence file can show the `@schedule`/ `@world` file next to an ordinary code file (the plan asks for a single `input.mple` per directory); (2) each `expected.luau` packs its prelude so every emission lands on the source's line (comments live after `return Gen`), because O-12 line correspondence is checked by `Harness.checkLines`.
- **D017 — Windows CI watch test treated as a timing flake (2026-12-09, closeout)** (no syntax change): `Rust (windows-latest)` job failed on run 48418525468 (head 8f1bf5e): `mint-cli --test strict_luaurc`, `watch_brings_the_file_back_on_the_next_rebuild` panicked at `assertion failed: !luaurc.exists()` (strict_luaurc.rs:212).
- **D015 — Nested git repository at docs/MINT for Mint's git-dependent checks (2026-12-09, M0/M1 follow-up)** (no syntax change): After D007, `zed_check.py` `rev` passes but `fetch` still fails: it clones `file://<docs/MINT>` and that path is not a git repository (in Mint's own repo `docs/MINT` *was* the repo root).
- **D014 — Diagnostic codes are provisional (2026-12-09, M2)** (no syntax change): The spec needs codes for new errors before the rename (M5) exists.
- **D010 — Built-in instance component name = `InstanceRef` (2026-12-09, M2, O-07)** (changes syntax): O-07 leaves the built-in component name open (`Ref`, `InstanceRef`, …) and requires checking collisions with Roblox globals and the "component name = type name" rule.
- **D009 — Reproducible order inside a phase (2026-12-09, M2, O-05)** (no syntax change): O-05 forbids promising an order inside a phase but requires the implementation to behave the same on every run.
- **D007 — Git-history-dependent Mint checks: prefetch instead of edit or drop (2026-12-09, M0 A4/CI)** (no syntax change): The import squashed Mint's history into one commit, so Mint's own `zed_check.py` `check_rev` (and the `Zed extension` CI job's "Grammar, queries and manifest" step) fail with `rev <hash> is not a commit of this repository`.
- **D005 — Priority-based RunService APIs are not `schedule` targets (2026-12-09, M0 Q15b)** (no syntax change): Should `schedule` map to `BindToRenderStep` / `BindToSimulation` / `BindToAnimation` (the priority/frequency callbacks)?
- **D003 — Tool bootstrap path (2026-12-09, M0)** (no syntax change): How to get rustc/cargo, luau-lsp, Lune and Rojo in a sandbox where crates.io, static.rust-lang.org and GitHub release assets are blocked (spike A2).

Full what / why / alternatives / how-to-overrule: `docs/maple/DECISIONS.md` (one section per id).

## Reading list (Round 1 — ordered, first what most affects the compiler)

1. **`docs/maple/SPEC.md` §16–§17** (grammar + example coverage) — *why:* the
   parser implements exactly this. *Look:* file kinds, comma rule, query prefix
   rule, `on` disambiguation. *Effort:* medium.
2. **`docs/maple/ROUND1_PLAN.md` §4** (milestones) — *why:* what each milestone
   must prove. *Look:* acceptance lines of M2–M5. *Effort:* short.
3. **`docs/maple/CODEGEN_NOTES.md`** — *why:* the emitter's contract (module
   shape, packing rule, O-12 line correspondence). *Look:* "Golden module
   shape" and "Line correspondence". *Effort:* medium.
4. **`docs/maple/SPEC.md` §13** (diagnostics `MAPLE0501`–`MAPLE0515`) — *why:*
   every error the compiler must produce. *Effort:* short.
5. **`docs/maple/GOLDEN_COVERAGE.md`** — *why:* which golden proves which
   feature; M5 acceptance runs them on real compiler output. *Effort:* short.
6. **This file's `high` decisions** (D008, D012, D018, D020, D021, D024,
   D025, D038, D039, D044) — *why:* the syntax-shaping calls, each with
   alternatives and an overrule path in `DECISIONS.md`. *Effort:* medium.
7. **`docs/maple/OWNER_CHECKS.md` R1-01…R1-05** — *why:* what only you can
   run (gate, Studio example, readable-output review). *Effort:* short.
8. **`docs/maple/GOLDEN_DIFF.md`** — *why:* every expected-vs-real
   difference on the 22 goldens, with verdicts (classes A–K). *Look:* the
   class table and the per-golden rows. *Effort:* short.
9. **`examples/first-game/main.mple` + `docs/maple/STUDIO_CHECK.md`** —
   *why:* one file that exercises every feature, and the only steps that
   need your Studio. *Effort:* medium (S1–S7).
