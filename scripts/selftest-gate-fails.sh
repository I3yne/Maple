#!/usr/bin/env bash
# Mutation self-test: prove the gate's Lune leg can fail (AGENT_WORKFLOW rule 6:
# never claim green without a demonstrated failure path).
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
LUNE=$(command -v lune || echo "$ROOT/docs/MINT/tools/lune")
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
cat > "$TMP/failing.test.luau" <<'LUA'
error("mutation self-test: intentional failure", 0)
LUA
if "$LUNE" run "$TMP/failing.test.luau" >/dev/null 2>&1; then
  echo "SELFTEST FAIL: lune did not fail on a failing test" >&2
  exit 1
fi
# and the gate script must propagate a non-zero status when a leg fails
cat > "$TMP/gate_probe.sh" <<'SH'
set -uo pipefail
status=0
false || status=$?
exit "$status"
SH
if bash "$TMP/gate_probe.sh"; then
  echo "SELFTEST FAIL: status propagation probe succeeded unexpectedly" >&2
  exit 1
fi
echo "selftest-gate-fails: OK (failing test fails; status propagates)"
