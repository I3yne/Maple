#!/usr/bin/env bash
# Mutation self-test for scripts/check-versions.sh (D047): the version
# check must accept pinned versions, reject unpinned downgrades, accept
# a MARKED restricted-egress fallback, and reject a missing tool.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
fail=0

# Pins come from the real setup-tools.sh; fake binaries print them.
PIN_LUNE=$(awk '/^fetch_tool lune-org\/lune /{print $3; exit}' docs/MINT/scripts/setup-tools.sh | sed 's/^v//')
PIN_RUST=$(sed -n 's/^RUST_PIN=//p' docs/MINT/scripts/setup-tools.sh | head -n1)
mkdir -p "$WORK/tools"
cat > "$WORK/lune" <<EOF
#!/usr/bin/env bash
echo "lune $PIN_LUNE"
EOF
cat > "$WORK/cargo" <<EOF
#!/usr/bin/env bash
echo "cargo $PIN_RUST (fake)"
EOF
chmod +x "$WORK/lune" "$WORK/cargo"

run() { # extra env assignments are passed by the caller via env
  MAPLE_LUNE="$WORK/lune" MAPLE_CARGO="$WORK/cargo" \
  MAPLE_MINT_TOOLS_DIR="$WORK/tools" \
  bash scripts/check-versions.sh
}

# (a) exact pins -> pass, and the versions are stated in the output
out=$(run 2>&1) && ok=1 || ok=0
if [ "$ok" != 1 ]; then
  echo "selftest-versions: FAIL (a) pinned versions rejected: $out" >&2; fail=1
elif ! printf '%s' "$out" | grep -q "lune $PIN_LUNE"; then
  echo "selftest-versions: FAIL (a) lune version not stated: $out" >&2; fail=1
elif ! printf '%s' "$out" | grep -q "cargo $PIN_RUST"; then
  echo "selftest-versions: FAIL (a) cargo version not stated: $out" >&2; fail=1
else
  echo "selftest-versions: (a) pinned versions accepted and stated OK"
fi

# (b) lune below pin, no fallback marker -> must FAIL
cat > "$WORK/lune" <<'EOF'
#!/usr/bin/env bash
echo "lune 0.9.0"
EOF
chmod +x "$WORK/lune"
if run >/dev/null 2>&1; then
  echo "selftest-versions: FAIL (b) unpinned lune 0.9.0 accepted" >&2; fail=1
else
  echo "selftest-versions: (b) unpinned lune rejected OK"
fi

# (c) same downgrade WITH setup-tools.sh's fallback marker -> warning, pass
touch "$WORK/tools/.binary-fallback.json"
if out=$(run 2>&1); then
  if printf '%s' "$out" | grep -q "fallback"; then
    echo "selftest-versions: (c) marked fallback accepted with warning OK"
  else
    echo "selftest-versions: FAIL (c) no fallback warning printed: $out" >&2; fail=1
  fi
else
  echo "selftest-versions: FAIL (c) marked fallback rejected: $out" >&2; fail=1
fi
rm -f "$WORK/tools/.binary-fallback.json"

# (d) missing lune -> must FAIL (the gate runs lune; it cannot skip)
if MAPLE_LUNE="$WORK/nope" MAPLE_CARGO="$WORK/cargo" \
   MAPLE_MINT_TOOLS_DIR="$WORK/tools" \
   bash scripts/check-versions.sh >/dev/null 2>&1; then
  echo "selftest-versions: FAIL (d) missing lune accepted" >&2; fail=1
else
  echo "selftest-versions: (d) missing lune rejected OK"
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
echo "SELFTEST PASS"
