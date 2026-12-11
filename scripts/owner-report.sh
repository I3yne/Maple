#!/usr/bin/env bash
# One-shot owner evidence collector (report rule I-13, REPORT_FORMAT.md
# section E). Writes everything scriptable to /tmp/owner_report.txt so
# the owner only has to run this one command and upload one file:
#
#     bash scripts/owner-report.sh && upload /tmp/owner_report.txt
#
# Sections: [1] git state + the Cargo.lock diff the Round 1 report was
# missing, [2] tool versions (stated), [3] the full Maple gate with
# exit code, time, test counts and failing test names, [4] PR/CI state
# (optional, needs gh). Pass --no-gate to skip section [3] (e.g. when
# re-uploading after only a git change).
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1
# D046: pick up the sandbox tools dir when present (the owner's machine
# has the tools on PATH via rokit; guarded so a missing dir is a no-op).
if [ -f docs/MINT/tools/env.sh ]; then
  # shellcheck disable=SC1091
  source docs/MINT/tools/env.sh
fi
OUT=/tmp/owner_report.txt
RUN_GATE=1
[ "${1:-}" = "--no-gate" ] && RUN_GATE=0

{
  echo "=== Maple owner report ==="
  echo "generated: $(date -u '+%Y-%m-%d %H:%M:%S UTC')  host: $(uname -srm)"

  echo
  echo "--- [1] git state ---"
  echo "branch:   $(git branch --show-current 2>/dev/null || echo '(detached)')"
  echo "HEAD:     $(git rev-parse HEAD 2>/dev/null) $(git log -1 --format=%s 2>/dev/null)"
  echo "upstream: $(git rev-parse --abbrev-ref '@{u}' 2>/dev/null || echo '(none)')"
  echo
  echo "git status --short:"
  git status --short 2>/dev/null || echo "(git status failed)"
  echo
  echo "git diff --stat -- Cargo.lock:"
  git diff --stat -- Cargo.lock 2>/dev/null || true
  echo "git diff -- Cargo.lock (the evidence the Round 1 report lacked):"
  git diff -- Cargo.lock 2>/dev/null || true
  echo "(empty diff above = Cargo.lock matches the committed tree)"

  echo
  echo "--- [2] tool versions (stated) ---"
  for t in cargo rustc lune luau-lsp rojo; do
    if command -v "$t" >/dev/null 2>&1; then
      echo "$t: $(command -v "$t") :: $("$t" --version 2>&1 | head -n1)"
    else
      echo "$t: NOT ON PATH"
    fi
  done
  echo "docs/MINT/tools present: $([ -d docs/MINT/tools ] && echo yes || echo no)"
  echo "scripts/check-versions.sh:"
  bash scripts/check-versions.sh 2>&1 || echo "(check-versions exit=$? — see above)"

  if [ "$RUN_GATE" = 1 ]; then
    echo
    echo "--- [3] Maple gate (bash scripts/check-all.sh) ---"
    start=$(date +%s)
    bash scripts/check-all.sh > /tmp/gate.log 2>&1
    gate_exit=$?
    end=$(date +%s)
    echo "gate EXIT=$gate_exit  wall=$((end - start))s  full log: /tmp/gate.log"
    echo "test results:"
    grep -E "^test result:|running [0-9]+ test" /tmp/gate.log | tail -n 40 || echo "(no test-result lines found)"
    echo "failing tests (if any):"
    grep -E "FAILED|panicked at|failures:" /tmp/gate.log | head -n 30 || echo "(none)"
    echo "gate tail:"
    tail -n 15 /tmp/gate.log
    echo "git status --short AFTER gate:"
    git status --short 2>/dev/null || true
  else
    echo
    echo "--- [3] Maple gate: SKIPPED (--no-gate) ---"
  fi

  echo
  echo "--- [4] PR / CI state (optional; needs gh) ---"
  if command -v gh >/dev/null 2>&1; then
    gh pr view 2 --repo I3yne/Maple --json headRefName,headRefOid,state,url \
      --template 'pr #2: {{.state}} {{.url}}
head: {{.headRefOid}} ({{.headRefName}})
' 2>&1 || echo "(gh pr view failed)"
    gh pr checks 2 --repo I3yne/Maple 2>&1 || echo "(gh pr checks failed)"
  else
    echo "gh not installed — paste the per-job CI state from the PR page instead."
  fi

  echo
  echo "=== end of report ==="
} > "$OUT" 2>&1

echo "wrote $OUT ($(wc -l < "$OUT") lines)"
