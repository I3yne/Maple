#!/usr/bin/env bash
# The Maple gate must leave the TRACKED working tree clean (D047): any
# check that mutates a tracked file — a stale Cargo.lock cargo silently
# re-resolved, a generator that rewrote a committed file — fails here.
#
# Untracked scratch is ignored on purpose: the CI gate tees gate.log
# into the workspace while it runs, and tests write git-ignored
# outputs (maple/codegen/real-output/, .cargo/, target/). Only files
# git already tracks count as the tree.
#
# MAPLE_ROOT override lets the mutation self-test run against a temp
# repo (same convention as gen-round-summary.sh).
set -uo pipefail
ROOT=${MAPLE_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}
cd "$ROOT" || exit 1
if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "clean-tree: not a git work tree; nothing to check"
  exit 0
fi
dirty=$(git status --porcelain --untracked-files=no)
if [ -n "$dirty" ]; then
  echo "check-clean-tree: FAIL — tracked working tree is dirty after the gate:" >&2
  printf '%s\n' "$dirty" >&2
  exit 1
fi
echo "clean-tree: tracked working tree clean"
exit 0
