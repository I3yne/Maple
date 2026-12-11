#!/usr/bin/env bash
# Mutation self-test for the ROUND_SUMMARY.md gate check (R1-M0(b)):
# a summary with (a) an unknown id, (b) a wrong title, or (c) a stale body
# MUST make scripts/gen-round-summary.sh --check fail.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
fail=0

run_check() { # $1 = mutated summary file; runs the real check in $WORK
  mkdir -p "$WORK/docs/maple"
  cp docs/maple/DECISIONS.md "$WORK/docs/maple/DECISIONS.md"
  cp "$1" "$WORK/docs/maple/ROUND_SUMMARY.md"
  MAPLE_ROOT="$WORK" bash "$ROOT/scripts/gen-round-summary.sh" --check >/dev/null 2>&1
}

# baseline: the real file passes
if bash scripts/gen-round-summary.sh --check >/dev/null 2>&1; then
  echo "selftest-round-summary: baseline OK"
else
  echo "selftest-round-summary: FAIL baseline does not pass" >&2
  exit 1
fi

# (a) unknown id
sed 's/D025/D999/g' docs/maple/ROUND_SUMMARY.md > "$WORK/a.md"
if run_check "$WORK/a.md"; then
  echo "selftest-round-summary: FAIL unknown id D999 was accepted" >&2; fail=1
else
  echo "selftest-round-summary: unknown id rejected OK"
fi

# (b) wrong title for an existing id
sed 's/D021 — `on change` drops the `old` parameter/D021 — wrong title here/' \
  docs/maple/ROUND_SUMMARY.md > "$WORK/b.md"
if run_check "$WORK/b.md"; then
  echo "selftest-round-summary: FAIL wrong title was accepted" >&2; fail=1
else
  echo "selftest-round-summary: wrong title rejected OK"
fi

# (c) stale body (delete a decision bullet → differs from regeneration)
grep -v 'D033' docs/maple/ROUND_SUMMARY.md > "$WORK/c.md"
if run_check "$WORK/c.md"; then
  echo "selftest-round-summary: FAIL stale summary was accepted" >&2; fail=1
else
  echo "selftest-round-summary: stale summary rejected OK"
fi

[[ $fail -eq 0 ]] && echo "SELFTEST PASS" || exit 1
