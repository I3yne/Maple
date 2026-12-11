# REPORT_FORMAT.md — format of every round's final report (I-13)

Standing rule **I-13 (owner): reports follow docs/maple/REPORT_FORMAT.md.**
The final chat message of a round **is the report only**: at most **60
lines of plain text**, no preamble, no offers to continue. The same text
is saved as `docs/maple/reports/<ROUND>_REPORT.md` (for Round 1b:
`docs/maple/reports/ROUND1B_REPORT.md`), committed and pushed with the
round's other files. Long logs never go in the message: they are files
under `docs/maple/reports/` referenced **by path**.

## Sections (in this order, lettered, one blank line between them)

**A. Branch / final head / PR / real CI.** Branch name; final head
commit (hash + subject); PR number and state; the **real CI result per
job of that exact head** (job name + status, from `gh`, never a
prediction, never the state of an earlier commit — O-24).

**B. Gate.** Exit code; wall-clock time; test count; names of failing
tests (or "none"); working tree clean after the gate: yes/no. One short
paragraph; the full log is a path under `docs/maple/reports/`.

**C. Milestones.** One line per milestone of the round's plan, in plan
order: `R1b-M1 — done — <the one command that proves it>`. Status is
exactly one of **done / partial / skipped** (skipped carries the
reason).

**D. Not verified here.** One line each for everything the workspace
cannot verify (owner machine, Roblox Studio, network-only things),
phrased as what was NOT run and where it IS checked (owner check id or
Studio step id).

**E. Needs from owner.** Numbered items `E1`, `E2`, … Every item is
either (a) an exact command to run, or (b) a yes/no decision with
options and a recommendation. **All scriptable checks belong in the one
script `scripts/owner-report.sh`, which writes `/tmp/owner_report.txt`**
— so E1 is always: *"run `bash scripts/owner-report.sh` and upload
`/tmp/owner_report.txt`"*. Items that need Studio clicks are listed
**separately** inside E (numbered like `E3`) and each states the exact
click/path and the **expected output** to report back.

**F. High-importance decisions.** Only the `importance: high` ids from
the **generated** `docs/maple/ROUND_SUMMARY.md` (never from chat
memory — F-03), one line each: `D0xx — title — what the owner should
decide/notice`.

**G. For the supervisor.** At most **5 file paths**, each with one line
saying why it matters and what to look for.

**H. Own section.** Needs, risks, uncertainties, and what would be
checked with more time — honest, no reassurance.

**Closing note.** One line: what the supervisor should ask to include
next round so this report can be complete without guessing (e.g. which
evidence to attach, which command outputs to paste).

## Hard rules

- Plain text, ≤ 60 lines total for the message.
- Facts come from runs, committed files, or fetched CI state; anything
  else is labelled "unverified".
- The report quotes/generated data only from `ROUND_SUMMARY.md`,
  `DECISIONS.md`, `SPEC.md` (F-03).
- Gate numbers in B are from a real `bash scripts/check-all.sh` run at
  the final head; CI numbers in A are from `gh` at the final head.
