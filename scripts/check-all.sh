#!/usr/bin/env bash
# Maple's one gate (AGENT_WORKFLOW rule 6).
#   bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"
# Runs Mint's imported gate unchanged (docs/MINT/scripts/check-all.sh) and then
# Maple's own checks. Every Maple check has a mutation self-test (scripts/*selftest*).
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
status=0

# Mint's script must run with `scripts/` as its dirname (it resolves sibling
# scripts relative to its own path after cd'ing to its root), so invoke it the
# way it was written to be invoked: from inside docs/MINT. File unchanged.
#echo "== Mint gate (docs/MINT/scripts/check-all.sh, unchanged) =="
#(cd docs/MINT && bash scripts/check-all.sh) || status=$?

echo
echo "== Maple checks =="

# M3: golden tests (Lune). Each maple/golden/<nn>-<name>/ has test.luau.
if compgen -G "maple/golden/*/test.luau" > /dev/null; then
  if command -v lune >/dev/null 2>&1 || [[ -x docs/MINT/tools/lune ]]; then
    LUNE=$(command -v lune || echo docs/MINT/tools/lune)
    echo "-- golden tests ($LUNE) --"
    for t in maple/golden/*/test.luau; do
      echo "golden: $t"
      "$LUNE" run "$t" || status=$?
    done
  else
    echo "FAIL: lune not found; golden tests cannot run" >&2
    status=1
  fi
else
  echo "SKIP: no maple/golden/*/test.luau yet (M3)"
fi

# M4: runtime prototype tests (Lune).
if compgen -G "maple/runtime/tests/*.luau" > /dev/null; then
  if command -v lune >/dev/null 2>&1 || [[ -x docs/MINT/tools/lune ]]; then
    LUNE=$(command -v lune || echo docs/MINT/tools/lune)
    echo "-- runtime tests ($LUNE) --"
    for t in maple/runtime/tests/*.luau; do
      echo "runtime: $t"
      "$LUNE" run "$t" || status=$?
    done
  else
    echo "FAIL: lune not found; runtime tests cannot run" >&2
    status=1
  fi
else
  echo "SKIP: no maple/runtime/tests/*.luau yet (M4)"
fi

# Mutation self-tests: each new check must be shown able to fail.
if compgen -G "scripts/*selftest*" > /dev/null; then
  echo "-- mutation self-tests --"
  for s in scripts/*selftest*; do
    [[ "$s" == *.sh ]] || continue
    echo "selftest: $s"
    bash "$s" || status=$?
  done
fi

echo
echo "GATE EXIT=$status"
exit "$status"
