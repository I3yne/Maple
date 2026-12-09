# Maple progress

## Resume point (updated after every sub-step)

- **Branch:** `round0-foundation` (from `origin/main` @ `4b36343`)
- **PR:** to be opened after this first push (GitHub refuses a PR with no commits)
- **Last commit:** (this commit)
- **Current milestone:** M0 — A (environment) done; B mostly done; C in progress
- **Next step:** M0 C — finish jecs Q-questions (Q1–Q14 source+Lune, Q15 RunService three-part survey) into `docs/maple/ROUND0_SPIKE.md`; meanwhile `setup-tools.sh` runs in background (luau-lsp source build; watch `/tmp/setup.log`)
- **Half-done:** spike file started with A1–A4 and B1–B2; A5 (tool setup result) pending; B3 (jecs loads in Lune) pending on Lune
- **Done this step:** D001–D003 recorded in `docs/maple/DECISIONS.md`; root `scripts/check-all.sh` v1 (Mint gate + Maple checks) created; root `.github/workflows/ci.yml` adapted (jobs: Maple gate, Rust (ubuntu/windows), Catalog and extension, Zed extension, Docs site); CI must be checked after push
- **Skipped / findings so far:**
  - `docs/maple/SPEC_DRAFT_v1.md` — **not found anywhere in the repo** (searched `find` + `git ls-tree -r HEAD` for `*SPEC*`; only hits are unrelated Mint files). The plan and inputs assume it exists; it was never committed. Recorded per plan rule; M2 will be built from `ROUND0_PLAN.md`, `ROUND0_INPUTS.md` and spike results only, and the M2 acceptance line about `git diff SPEC_DRAFT_v1.md` is vacuous. Not guessed at, not recreated.
  - `docs/maple/MINT_SNAPSHOT.md` (read-first item 4) — also missing; recorded below.
  - **Real layout vs plan:** the whole Mint project is imported under `docs/MINT/` (Cargo.toml, `crates/`, `runtime/`, `scripts/`, `tests/`, `site/`, …), not only its documents. Mint's docs are at `docs/MINT/docs/`. The gate is `docs/MINT/scripts/check-all.sh`, not repo-root `scripts/check-all.sh` (there is no repo-root `scripts/` yet).
  - Sandbox tools: only `node v22.22.3` / `npm` present; `rustc`, `cargo`, `lune`, `luau-lsp`, `rojo`, `wally`, `stylua`, `selene` all absent (M0 A will confirm against Mint's pins).

## Round 0 status table

(to be filled per milestone)

## Owner verification

(pending)

## CI record

(pending)

## Closeout

(pending)
