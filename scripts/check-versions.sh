#!/usr/bin/env bash
# State and check the versions of the tools the Maple gate itself runs (D047).
#
# The pins are read from docs/MINT/scripts/setup-tools.sh — the single
# source of truth for tool versions (RUST_PIN and the lune fetch line) —
# so this script cannot drift from the installer. Policy, mirroring
# setup-tools.sh itself:
#   * tool missing            -> FAIL (the gate runs lune and cargo; it
#                                cannot claim green without them);
#   * version >= pin          -> ok, printed;
#   * version < pin, but setup-tools.sh marked a restricted-egress
#     fallback (.fallback.json / .binary-fallback.json in the tools dir)
#                                -> WARNING, exit 0 (documented substitution);
#   * version < pin, no marker -> FAIL.
#
# Overrides (used by scripts/selftest-versions.sh): MAPLE_LUNE,
# MAPLE_CARGO, MAPLE_MINT_TOOLS_DIR.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1
SETUP=docs/MINT/scripts/setup-tools.sh
TOOLS_DIR=${MAPLE_MINT_TOOLS_DIR:-docs/MINT/tools}
status=0

PIN_RUST=$(sed -n 's/^RUST_PIN=//p' "$SETUP" | head -n1)
PIN_LUNE=$(awk '/^fetch_tool lune-org\/lune /{print $3; exit}' "$SETUP" | sed 's/^v//')
if [ -z "$PIN_RUST" ] || [ -z "$PIN_LUNE" ]; then
  echo "check-versions: cannot read tool pins from $SETUP" >&2
  exit 1
fi

# lune: MAPLE_LUNE, then PATH, then Mint's tool dir (D046 order).
LUNE=${MAPLE_LUNE:-}
if [ -z "$LUNE" ] && command -v lune >/dev/null 2>&1; then LUNE=$(command -v lune); fi
if [ -z "$LUNE" ] && [ -x "$TOOLS_DIR/lune" ]; then LUNE=$TOOLS_DIR/lune; fi

# cargo: MAPLE_CARGO, then PATH, then Mint's env.sh.
CARGO=${MAPLE_CARGO:-}
if [ -z "$CARGO" ] && command -v cargo >/dev/null 2>&1; then CARGO=$(command -v cargo); fi
if [ -z "$CARGO" ] && [ -f "$TOOLS_DIR/env.sh" ]; then
  # shellcheck disable=SC1091
  CARGO=$(source "$TOOLS_DIR/env.sh" >/dev/null 2>&1; command -v cargo || true)
fi

# ver_ge A B: true when A >= B (numeric dot-segment comparison).
ver_ge() {
  [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -n1)" = "$2" ]
}

check_tool() { # name, path-to-binary, pin, fallback-marker
  local name=$1 actual=$2 pin=$3 marker=$4 got num
  if [ -z "$actual" ] || [ ! -x "$actual" ]; then
    echo "check-versions: FAIL — $name not found (required pin $pin from $SETUP)" >&2
    status=1
    return
  fi
  if ! got=$("$actual" --version 2>/dev/null | head -n1); then
    echo "check-versions: FAIL — $name --version failed at $actual" >&2
    status=1
    return
  fi
  num=$(printf '%s' "$got" | grep -oE '[0-9]+(\.[0-9]+)+' | head -n1)
  if [ -z "$num" ]; then
    echo "check-versions: FAIL — $name version unparsable: $got" >&2
    status=1
    return
  fi
  if ver_ge "$num" "$pin"; then
    echo "version ok: $name $num (pin $pin) — $actual"
  elif [ -f "$marker" ]; then
    echo "version WARNING: $name $num is below pin $pin; setup-tools.sh marked a restricted-egress fallback ($marker)" >&2
  else
    echo "check-versions: FAIL — $name $num is below required pin $pin (from $SETUP) and no fallback marker at $marker" >&2
    status=1
  fi
}

check_tool lune "$LUNE" "$PIN_LUNE" "$TOOLS_DIR/.binary-fallback.json"
check_tool cargo "$CARGO" "$PIN_RUST" "$TOOLS_DIR/.fallback.json"
echo "pins: lune $PIN_LUNE, cargo $PIN_RUST (source: $SETUP)"
exit "$status"
