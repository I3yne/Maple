#!/usr/bin/env bash
# Mutation self-test for scripts/check-clean-tree.sh (D047): a tracked
# modification must fail the check; a clean tree, an untracked scratch
# file, and a non-repo directory must pass.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
WORK=$(mktemp -d)
NOGIT=$(mktemp -d)
trap 'rm -rf "$WORK" "$NOGIT"' EXIT
fail=0

git -C "$WORK" init -q
git -C "$WORK" -c user.email=selftest@test -c user.name=selftest commit -q --allow-empty -m init
echo x > "$WORK/tracked.txt"
git -C "$WORK" -c user.email=selftest@test -c user.name=selftest add tracked.txt
git -C "$WORK" -c user.email=selftest@test -c user.name=selftest commit -qm add

check() { MAPLE_ROOT="$WORK" bash "$ROOT/scripts/check-clean-tree.sh"; }

# (a) clean tree -> pass
if check >/dev/null 2>&1; then
  echo "selftest-clean-tree: (a) clean tree accepted OK"
else
  echo "selftest-clean-tree: FAIL (a) clean tree rejected" >&2; fail=1
fi

# (b) untracked scratch only -> pass (CI tees gate.log while the gate runs)
echo scratch > "$WORK/untracked.txt"
if check >/dev/null 2>&1; then
  echo "selftest-clean-tree: (b) untracked scratch accepted OK"
else
  echo "selftest-clean-tree: FAIL (b) untracked scratch rejected" >&2; fail=1
fi

# (c) tracked modification -> must FAIL
echo dirty >> "$WORK/tracked.txt"
if check >/dev/null 2>&1; then
  echo "selftest-clean-tree: FAIL (c) dirty tracked tree accepted" >&2; fail=1
else
  echo "selftest-clean-tree: (c) dirty tracked tree rejected OK"
fi

# (d) tracked deletion -> must FAIL
rm "$WORK/tracked.txt"
if check >/dev/null 2>&1; then
  echo "selftest-clean-tree: FAIL (d) tracked deletion accepted" >&2; fail=1
else
  echo "selftest-clean-tree: (d) tracked deletion rejected OK"
fi

# (e) directory that is not a git work tree -> pass with a note
# (must live OUTSIDE $WORK: git would otherwise find $WORK/.git above it)
if MAPLE_ROOT="$NOGIT" bash "$ROOT/scripts/check-clean-tree.sh" >/dev/null 2>&1; then
  echo "selftest-clean-tree: (e) non-repo accepted OK"
else
  echo "selftest-clean-tree: FAIL (e) non-repo rejected" >&2; fail=1
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
echo "SELFTEST PASS"
