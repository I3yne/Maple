# RENAME_PLAN.md — Mint → Maple rename inventory (M5)

**Scope.** Every place that must change for the Maple fork: `.mint`→`.mple`,
`mint`→`maple`, `Mint`→`Maple`, `MINT`→`MAPLE`, diagnostic prefix, config
file name, directory names, env vars, CI, and the tests that pin names.
Proposed names are **provisional decisions** (recorded in `DECISIONS.md`
D016); the owner can override any row before Round 1 applies the plan.

**Counts (reconciled Round 0b B5, run 2026-12-09).** One method, stated here
and in `ROUND0_SPIKE.md` §D — **method M:** count occurrences of the literal
substring `.mint` (case-sensitive) in every tracked or untracked text file of
the repository (binary files skipped by NUL sniff), excluding `.git/`,
`node_modules/`, and `docs/MINT/tools/`. **The one number: 3,968 occurrences
of `.mint` repo-wide** (3,944 inside `docs/MINT/`, 24 in the rest of the
repository), across 434 files. The earlier `4,986` figure used a different,
wider grep scope and is withdrawn; the earlier `3,945` figure in
`ROUND0_SPIKE.md` §D was the `docs/MINT/` subtotal only (and its total row did
not sum its own rows) — both files now state method M. Supporting detail
(method `grep -ril mint` for the word, excluding `.git`, `node_modules`,
`docs/MINT/tools`): 1,657 files contain the string; **182** tracked
`.mint` source files (`git ls-files '*.mint'`); top identifier tokens:
`mint` 14,150, `Mint` 9,326, `MintRemotes` 460, `MintSchedule` 227,
`MintBootstrap` 209, `mintmap` 188, `mintcache` 155, `mintRequire` 154,
`MintShared` 136, `MintBuildInfo` 109. `MINT_*` env vars: 60+ distinct
(`MINT_ROUND`, `MINT_SANDBOX_OFFLINE`, `MINT_BIN`, …). Diagnostic codes
`MINT####`: 20+ distinct, 1,900+ occurrences (`MINT0101` 198×, `MINT0320`
153×, `MINT0001` 139×, …).

## 1. Rename rules (apply in this order — mechanical first, semantic last)

| # | rule | example | risk |
|---|---|---|---|
| 1 | source extension `.mint` → `.mple` (I-04) | `Foo.mint` → `Foo.mple` | file paths appear inside 182 files and in grammar/tree-sitter queries; must move with the grammar |
| 2 | crate/package dirs `crates/mint-*` → `crates/maple-*` | `mint-core` → `maple-core` | Cargo.toml `name =` + every `use mint_core::` import + CI job matrix; do crates LAST (see order §4) |
| 3 | `tree-sitter-mint` → `tree-sitter-maple` | grammar dir | `extension.toml` `path`, grammar queries, `zed_check` rev check |
| 4 | identifiers `mint*`/`Mint*` → `maple*`/`Maple*` | `MintRemotes` → `MapleRemotes`, `mintRequire` → `mapleRequire` | **collision check required**: `Maple*` names must not collide with Roblox globals or the component-name = type-name rule (O-07) |
| 5 | env vars `MINT_*` → `MAPLE_*` | `MINT_BIN` → `MAPLE_BIN` | scripts and CI read these; rename in the same commit as the reader |
| 6 | diagnostic prefix `MINT####` → `MAPLE####` | `MINT0101` → `MAPLE0101` | codes are pinned by zed `error codes` check, docs site, and fixtures; SPEC already uses `MAPLE05xx` |
| 7 | config file name | `.mint.toml` → `.maple.toml` (provisional; alternative `.mple.toml`) | loader + docs + fixtures |
| 8 | directory names `zed`, `extension`, `site` | **keep as-is** (they are not Mint-branded); only their *contents* change (rule 4/6) | low |
| 9 | prose `Mint` → `Maple` in docs/README/comments | | do AFTER code renames so git history of code is greppable |
| 10 | `.mple` extension in tree-sitter grammar + lexers | `".mint"` string literals | grammar + parser + lsp + rojo project files together |

## 2. Inventory by area (counts from the run above)

| area | contains `mint`? | what changes | proposed name | reason |
|---|---|---|---|---|
| `docs/MINT/**` (read-only import) | everything | **nothing in Round 0** (read-only rule); this whole tree is the *reference*, not the fork | n/a | Mint stays Mint |
| `docs/MINT/crates/mint-cli`, `mint-core` | 2 crates | rule 2 | `maple-cli`, `maple-core` | crate identity |
| `docs/MINT/crates/fake-luau-lsp` | no `mint` in name | keep | — | not Mint-branded |
| `docs/MINT/tree-sitter-mint/` | dir + `grammar.js` | rules 3, 10 | `tree-sitter-maple` | grammar identity |
| `docs/MINT/scripts/*.py|sh` (82 files) | `mint_bin`, `MINT_*` vars, `MINT0###` codes | rules 4, 5, 6 | `maple_bin`, `MAPLE_*`, `MAPLE####` | tooling contract |
| `docs/MINT/zed/extension.toml` | `name = "mint"`, grammar `path`, `rev` | rules 4, 3 | `name = "maple"`, path `../tree-sitter-maple` | editor extension id |
| `docs/MINT/extension/` | crate + manifest | rule 2/4 | `maple-extension` | VS Code extension id |
| `docs/MINT/site/` | `MINT_PAGES`, titles | rules 5, 9 | `MAPLE_PAGES`, Maple prose | docs identity |
| `docs/MINT/runtime/` (15 modules) | `Mint.luau`, `MintRemotes`, `MintSchedule`, … | rule 4 | `Maple.luau`, `MapleRemotes`, `MapleSchedule`, … | API identity; **collision check per name** (O-07) |
| `docs/MINT/data/*.json` + diagnostics tables | `MINT####` codes | rule 6 | `MAPLE####` | code identity |
| `docs/MINT/tests/fixtures` (30 dirs, 182 `.mint` files) | file names + assertions | rules 1, 6 | `.mple` + `MAPLE####` | fixtures pin the names — rename + update assertions in the SAME commit |
| `docs/MINT/plugins/` | `Mint*` plugin ids | rule 4 | `Maple*` | plugin identity |
| `docs/MINT/bench/`, `spikes/` | `MINT_ROUND` etc. | rules 4, 5 | `MAPLE_ROUND` … | tooling |
| `scripts/` (Maple root: `check-all.sh`, `prepare-mint-git.sh`) | `Mint gate`, `MINT_BIN`-adjacent comments, `I3yne/Mint` URLs | rule 9 + keep upstream URLs | comments say "Mint upstream"; **URLs stay `github.com/I3yne/Mint`** (they fetch Mint's grammar rev — D007) | docs clarity, no behaviour change |
| `.github/workflows/ci.yml` | job names, `Mint gate` step, `I3yne/Mint` URLs | rule 9 for names; **URLs stay** | job `Maple gate` | same as scripts |
| `maple/**` (our code) | `docs/maple` mentions of Mint are *citations* | rule 9 selectively | — | citations of Mint stay Mint |
| `vendor/jecs` | 1 file (README mention) | none | — | vendored, do not touch |
| root `Cargo.toml`/workspace | inherits docs/MINT workspace | follows rule 2 | — | with crates |

## 3. Tests that pin names (rename blockers — must move together)

- `docs/MINT/scripts/zed_check.py` checks: `error codes` (MINT#### table),
  `grammar`/`rev`/`fetch` (tree-sitter-mint path + extension.toml), `catalog`
  (file counts incl. `.mint`), `docs` (ZED.md result lines).
- `docs/MINT/tests/**` fixture assertions containing literal `MINT####`,
  `mint` strings, `.mint` paths (grep count: `MINT0101` alone 198×).
- Rust unit tests asserting crate/module names (`mint-core` paths in
  `Cargo.toml`-relative imports).
- The **Maple** gate (`scripts/check-all.sh`) pins nothing Mint-named except
  the documented `docs/MINT` read-only path — do not rename that path.

## 4. Execution order (for Round 1; Round 0 only proposes)

1. Extension `.mint`→`.mple` across grammar, lexers, lsp, fixtures (one commit,
   all tests green after).
2. Env vars + config file (reader and writer same commit).
3. Diagnostics `MINT####`→`MAPLE####` (data + code + fixtures + docs site).
4. Identifiers in `runtime/`, `scripts/`, `plugins/` with collision checks.
5. Crate/dir renames (`mint-*`, `tree-sitter-mint`) + Cargo/CI matrix.
6. Prose/docs last.

**Risks:** (a) partial renames break zed checks — always run the full gate
after each step; (b) `Mint` inside strings used as *upstream* references
(`github.com/I3yne/Mint`, grammar `rev`) must NOT be renamed — they address the
read-only upstream; (c) Roblox-global collisions for `Maple*` runtime names
(check against `docs/MINT/data` Roblox API dump before step 4).

## 5. Round 0 compliance note

Per the round rules, **no rename was executed** — `docs/MINT` is untouched
(nested-repo setup, D015, modified no file), and Maple-side files mention
Mint only in comments/provenance. This plan is the deliverable.
