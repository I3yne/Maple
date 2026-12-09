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

### A5. Tool setup result (pending)

(to be filled when `setup-tools.sh` finishes)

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

### B3. jecs loads standalone (pending Lune run — after A5)

## C. jecs questions Q1–Q15

(Written incrementally; each question gets its own finding. Lune-run evidence marked "run"; source-only evidence marked "source".)

(to be filled — see following findings)

## D. Mint facts for reuse

(to be filled)
