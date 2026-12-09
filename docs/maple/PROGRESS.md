# Maple progress

## Resume point (updated after every sub-step)

_Where to continue. Update this after every sub-step. Never ask the owner; the owner's `continue` resumes here._

**Current step:** M3 golden output in progress. M0–M2 and M4 modules are DONE (see Actions below).
**Next actions:** (1) collect the background root gate at `/tmp/gate.log` (A6 re-run + M2 gate; it was in
Mint's slow `lsp real` tests and predates the new maple tests — re-run the gate at M4 closeout to cover
them); (2) M3: `maple/codegen/` harness + 12 feature dirs (input.mple, expected.luau, test.luau) +
CODEGEN_NOTES.md; (3) M5 RENAME_PLAN.md; (4) M6 housekeeping + closeout report (plan §6).
**Rules in force:** no compiler code; Mint read-only; gate = `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo EXIT=$?`;
never claim green without the real exit; skip-with-reason + record small choices in DECISIONS.md.

## Round 0 status table

(to be filled per milestone)

## Owner verification

(pending)

## CI record

(pending)

## Closeout

(pending)
