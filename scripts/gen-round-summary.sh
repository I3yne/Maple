#!/usr/bin/env bash
# Generate docs/maple/ROUND_SUMMARY.md from docs/maple/DECISIONS.md
# (ROUND1_PLAN rule 4; F-03: chat summaries are not authoritative).
#
#   scripts/gen-round-summary.sh          regenerate the file
#   scripts/gen-round-summary.sh --check  fail if the committed file is stale,
#                                         mentions a decision id that does not
#                                         exist, or gives a wrong title
#
# The reading list's decision ids are GENERATED from DECISIONS.md
# (importance + changes-syntax, R1b-M4/D053); the file-pointer items are
# authored here — edit this script to change them, then regenerate.
set -uo pipefail
# MAPLE_ROOT override lets the mutation self-test run against a temp copy.
ROOT=${MAPLE_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}
cd "$ROOT"
exec python3 - "$@" <<'PYEOF'
import re, sys, pathlib

CHECK = "--check" in sys.argv[1:]
DECISIONS = pathlib.Path("docs/maple/DECISIONS.md")
SUMMARY = pathlib.Path("docs/maple/ROUND_SUMMARY.md")

# {reading_ids} is filled from parse_decisions(): every id whose
# importance is high OR changes-syntax is yes, ascending (D053).
READING_LIST = """\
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
6. **This file's high / syntax-changing decisions** ({reading_ids}) — *why:*
   every decision marked `importance: high` or `changes-syntax: yes`, each
   with alternatives and an overrule path in `DECISIONS.md` (list generated
   from those fields, D053). *Effort:* medium.
7. **`docs/maple/OWNER_CHECKS.md` R1-01…R1-05** — *why:* what only you can
   run (gate, Studio example, readable-output review). *Effort:* short.
8. **`docs/maple/GOLDEN_DIFF.md`** — *why:* every expected-vs-real
   difference on the 22 goldens, with verdicts (classes A–K). *Look:* the
   class table and the per-golden rows. *Effort:* short.
9. **`examples/first-game/main.mple` + `docs/maple/STUDIO_CHECK.md`** —
   *why:* one file that exercises every feature, and the only steps that
   need your Studio. *Effort:* medium (S1–S7).
"""

def parse_decisions(text: str):
    """Return list of dicts: id, title, importance, syntax, blurb."""
    entries = []
    parts = re.split(r"(?m)^(## (D\d{3}) — (.*))$", text)
    # parts: [preamble, fullheader, id, title, body, ...]
    for i in range(1, len(parts), 4):
        _full, did, title, body = parts[i], parts[i + 1], parts[i + 2], parts[i + 3]
        imp = re.search(r"(?m)^- \*\*importance:\*\* (\w+)", body)
        syn = re.search(r"(?m)^- \*\*changes-syntax:\*\* (yes|no)", body)
        if not imp or not syn:
            raise SystemExit(f"DECISIONS.md: {did} is missing importance/changes-syntax lines")
        # first sentence of the What/Question line = one-line blurb
        blurb = ""
        m = re.search(r"(?m)^- \*\*(?:What|Question):\*\* (.*)$", body)
        if m:
            # value may wrap over continuation lines (until the next bullet)
            start = m.start(1)
            tail = body[start:]
            lines, cont = [], []
            for ln in tail.split("\n"):
                if lines and ln.startswith("- **"):
                    break
                cont.append(ln)
            blurb = " ".join(x.strip() for x in cont)
            blurb = re.split(r"(?<=[.!?])\s", blurb)[0]
            blurb = re.sub(r"\s+", " ", blurb)
        entries.append({"id": did, "title": title.strip(),
                        "importance": imp.group(1), "syntax": syn.group(1),
                        "blurb": blurb})
    return entries

def render(entries):
    order = {"high": 0, "medium": 1, "low": 2}
    # order: tiers high->medium->low; inside a tier newest first (higher id)
    def tier_key(e):
        return (order[e["importance"]], -int(e["id"][1:]))
    ranked = sorted(entries, key=tier_key)
    lines = [
        "# ROUND_SUMMARY.md — generated; do not edit by hand",
        "",
        "Produced by `scripts/gen-round-summary.sh` from `docs/maple/DECISIONS.md`",
        "(ROUND1_PLAN rule 4). F-03: chat summaries are not authoritative — this",
        "file and `DECISIONS.md` are. The gate fails if this file is stale or if it",
        "mentions a decision id or title that `DECISIONS.md` does not have.",
        "Regenerate after every new decision: `scripts/gen-round-summary.sh`.",
        "",
        "## Decisions ranked by importance to the owner",
        "",
    ]
    for tier in ("high", "medium", "low"):
        group = [e for e in ranked if e["importance"] == tier]
        if not group:
            continue
        lines.append(f"### {tier}")
        lines.append("")
        for e in group:  # ranked order: newest first inside the tier
            syn = "changes syntax" if e["syntax"] == "yes" else "no syntax change"
            lines.append(f"- **{e['id']} — {e['title']}** ({syn}): {e['blurb']}")
        lines.append("")
    lines.append("Full what / why / alternatives / how-to-overrule: "
                 "`docs/maple/DECISIONS.md` (one section per id).")
    lines.append("")
    # R1b-M4 (D053): the reading list's decision ids come from the data —
    # importance=high OR changes-syntax=yes — never hand-maintained.
    reading_ids = ", ".join(
        e["id"] for e in sorted(entries, key=lambda e: int(e["id"][1:]))
        if e["importance"] == "high" or e["syntax"] == "yes"
    )
    lines.append(READING_LIST.replace("{reading_ids}", reading_ids))
    return "\n".join(lines).rstrip("\n") + "\n"

def check(committed: str, entries):
    """Explicit id/title validation + freshness; returns list of problems."""
    problems = []
    by_id = {e["id"]: e for e in entries}
    # every "Dnnn — Title" bullet must match DECISIONS.md exactly
    for m in re.finditer(r"(?m)^- \*\*(D\d{3}) — ([^*]+)\*\*", committed):
        did, title = m.group(1), m.group(2).strip()
        if did not in by_id:
            problems.append(f"{did} is mentioned but does not exist in DECISIONS.md")
        elif title != by_id[did]["title"]:
            problems.append(f"{did} title mismatch: summary says {title!r}, "
                            f"DECISIONS.md says {by_id[did]['title']!r}")
    # any bare Dnnn token anywhere must exist
    for did in set(re.findall(r"\bD\d{3}\b", committed)):
        if did not in by_id:
            problems.append(f"{did} mentioned but does not exist in DECISIONS.md")
    # freshness
    expected = render(entries)
    if committed != expected:
        problems.append("ROUND_SUMMARY.md is stale (differs from regeneration)")
    return problems

entries = parse_decisions(DECISIONS.read_text(encoding="utf-8"))
if not entries:
    raise SystemExit("DECISIONS.md: no decisions parsed")

if CHECK:
    if not SUMMARY.is_file():
        print("FAIL: docs/maple/ROUND_SUMMARY.md is missing", file=sys.stderr)
        sys.exit(1)
    problems = check(SUMMARY.read_text(encoding="utf-8"), entries)
    if problems:
        for p in problems:
            print(f"FAIL: {p}", file=sys.stderr)
        print("run: scripts/gen-round-summary.sh", file=sys.stderr)
        sys.exit(1)
    print(f"round-summary check: OK ({len(entries)} decisions, file fresh, "
          "ids/titles match)")
else:
    SUMMARY.write_text(render(entries), encoding="utf-8")
    print(f"generated docs/maple/ROUND_SUMMARY.md from {len(entries)} decisions")
PYEOF
