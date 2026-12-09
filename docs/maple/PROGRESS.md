# Maple progress

## Resume point (updated after every sub-step)

- **Branch:** `round0-foundation` (from `origin/main` @ `4b36343`), PR #1 open (do not merge)
- **Last commit:** (this commit)
- **Current milestone:** M0 nearly done (A6 Mint-gate run still executing — watch `/tmp/gate-mint-m0.log`, process started from `nohup bash /home/user/Maple/docs/MINT/scripts/check-all.sh`); M1 written
- **Next step:** (1) record A6 result in `ROUND0_SPIKE.md` when the local Mint gate finishes; (2) run the root gate `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo EXIT=$?` for the M0+M1 milestone and commit; (3) M2 — write `docs/maple/SPEC.md` from PLAN + INPUTS + spike (SPEC_DRAFT_v1.md does not exist anywhere — see below)
- **Half-done:** CI run 48407464206 in progress (fixes D007: zed grammar-rev prefetch + setup-zed-tools in the Maple gate job + gate log artifact); previous run 48403246880: Rust(ubuntu/windows), Catalog, Docs site GREEN; Zed + Maple gate FAILED (causes diagnosed in D007 — expected green after this push)
- **Tooling now available:** `docs/MINT/tools/{luau-lsp 1.70.1, lune 0.10.5, rojo 7.7.0}`, rustc/cargo 1.97.0 fallback via Mint setup (`SETUP_EXIT=0`, log `/tmp/setup.log`), Python tree-sitter binding installed (`setup-zed-tools.sh` EXIT=0), grammar commit `8c1e258…` prefetched from `https://github.com/I3yne/Mint` (D007)
- **Skipped / findings so far:** (full list at top of file; new this step) M1 audit written to `docs/maple/MINT_AUDIT.md` (88/88 src files, 16 top-level dirs, 82 scripts, 15 runtime modules)

## Round 0 status table

(to be filled per milestone)

## Owner verification

(pending)

## CI record

(pending)

## Closeout

(pending)
