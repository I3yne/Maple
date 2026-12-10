#!/usr/bin/env bash
# Opt-in full Mint gate (ROUND0_INPUTS O-19, R1-M0(a)).
# The Maple gate (scripts/check-all.sh) no longer calls this: Mint is an
# unchanged reference snapshot and its gate is slow. Run this when you touch
# anything under docs/MINT/ (the two logged Round 0b edits) or want the
# imported gate's result.
#
# Mint's script must run with `scripts/` as its dirname (it resolves sibling
# scripts relative to its own path after cd'ing to its root), so invoke it the
# way it was written to be invoked: from inside docs/MINT. File unchanged.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
echo "== Mint gate (docs/MINT/scripts/check-all.sh, unchanged; opt-in) =="
(cd docs/MINT && bash scripts/check-all.sh)
