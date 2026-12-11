#!/usr/bin/env bash
# Contract self-test (D046/D047): the gate's tool/version/lock wiring
# must stay in place. Each line here pins one piece of the fix for the
# Round 1 owner gate failure; removing any of them turns this selftest
# red inside the gate's mutation-selftest section.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1
fail=0

need() { # file, fixed-string, why
  if ! grep -qF -- "$2" "$1"; then
    echo "selftest-gate-wiring: FAIL — $1 no longer contains: $2 ($3)" >&2
    fail=1
  fi
}

# D047: gate builds/tests with --locked (twice: build + test)
[ "$(grep -c -- '--locked' scripts/check-all.sh)" -ge 2 ] || {
  echo "selftest-gate-wiring: FAIL — check-all.sh must pass --locked to cargo build and cargo test" >&2
  fail=1
}
# D047: gate runs the version check and the post-gate clean-tree check
need scripts/check-all.sh "scripts/check-versions.sh" "version check wired"
need scripts/check-all.sh "scripts/check-clean-tree.sh" "post-gate dirty check wired"
# D046: gate requires tools (skip becomes fail inside cargo test)
need scripts/check-all.sh "export MAPLE_REQUIRE_TOOLS=1" "require-tools flag wired"

# D046: the two lune-running Rust tests must go through the shared
# policy helper, never a hardcoded install path.
need crates/maple-core/tests/codegen_goldens.rs "common::require_lune" "goldens use shared lookup"
need crates/maple-core/tests/codegen_behaviour.rs "common::require_lune" "behaviour uses shared lookup"
if grep -q 'join("docs/MINT/tools/lune")' crates/maple-core/tests/*.rs; then
  echo "selftest-gate-wiring: FAIL — a test hardcodes docs/MINT/tools/lune again (D046 lookup order)" >&2
  fail=1
fi
# D046: the line-correspondence selftest must not die on a missing env.sh
if grep -q '^source docs/MINT/tools/env.sh$' scripts/selftest-line-correspondence.sh; then
  echo "selftest-gate-wiring: FAIL — selftest-line-correspondence.sh sources env.sh unguarded" >&2
  fail=1
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
echo "selftest-gate-wiring: OK"
echo "SELFTEST PASS"
