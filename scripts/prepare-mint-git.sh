#!/usr/bin/env bash
# Make docs/MINT a fetchable git repository for Mint's own checks.
#
# Mint's zed_check.py runs `rev` (compare the grammar tree against the commit
# named in zed/extension.toml) and `fetch` (clone that commit through a
# file:// URL of docs/MINT, compile the grammar). Both assume docs/MINT is the
# root of a git clone that contains Mint's history; in this repository the
# import is a subdirectory with a squashed history (D007/D015).
#
# This script initialises a NESTED repository at docs/MINT (its .git is never
# committed — see the root .gitignore), fetches the grammar commit from
# upstream Mint as the branch `mint-import` (so file:// fetches can advertise
# it), and commits the imported working tree so `git ls-files` lists it.
# No file under docs/MINT is modified.
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT/docs/MINT"

REV=$(grep -oP '(?<=^rev = ")[0-9a-f]{40}' zed/extension.toml)

if [ -d .git ]; then
  # Already prepared: make sure the grammar commit is still advertised.
  git show-ref --verify --quiet refs/heads/mint-import || {
    git fetch --depth 1 https://github.com/I3yne/Mint "$REV"
    git update-ref refs/heads/mint-import "$REV"
  }
  exit 0
fi

git init -q
git fetch --depth 1 https://github.com/I3yne/Mint "$REV"
git update-ref refs/heads/mint-import "$REV"
git -c user.email=maple@local -c user.name=maple add -A
git -c user.email=maple@local -c user.name=maple commit -q \
  -m "Maple import working tree (nested repo for Mint's zed checks; docs/maple/DECISIONS.md D015)"
echo "docs/MINT prepared: branch mint-import -> $REV"
