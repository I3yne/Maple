#!/usr/bin/env bash
# Maple's one gate (AGENT_WORKFLOW rule 6).
#   bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"
# Maple-only since Round 1 R1-M0(a) (O-19): Mint's imported gate is NOT run
# here (too slow, Mint is unchanged); the opt-in path is scripts/check-mint.sh.
# Every Maple check has a mutation self-test (scripts/*selftest*).
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
status=0

# D046: inside the gate a missing external tool is a FAILURE, never a
# skip. Plain `cargo test` (CI rust jobs) leaves the flag unset and the
# lune-dependent tests skip with a loud note instead.
export MAPLE_REQUIRE_TOOLS=1

echo
echo "== Maple checks =="

# D047: state and check the tool versions the gate is about to use
# (pins read from docs/MINT/scripts/setup-tools.sh).
bash scripts/check-versions.sh || status=$?

# M3: golden tests (Lune). Each maple/golden/<nn>-<name>/ has test.luau.
if compgen -G "maple/golden/*/test.luau" > /dev/null; then
  if command -v lune >/dev/null 2>&1 || [[ -x docs/MINT/tools/lune ]]; then
    LUNE=$(command -v lune || echo "$ROOT/docs/MINT/tools/lune")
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
    LUNE=$(command -v lune || echo "$ROOT/docs/MINT/tools/lune")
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

# O-12 line correspondence + other maple/codegen checks. These use paths
# relative to their own directory, so run them with cwd = maple/codegen.
if compgen -G "maple/codegen/*.test.luau" > /dev/null; then
  if command -v lune >/dev/null 2>&1 || [[ -x docs/MINT/tools/lune ]]; then
    # Absolute path: this section runs with cwd = maple/codegen, where a
    # repo-relative fallback would not resolve (CI's 127, 2026-12-10).
    LUNE=$(command -v lune || echo "$ROOT/docs/MINT/tools/lune")
    echo "-- codegen checks ($LUNE) --"
    for t in maple/codegen/*.test.luau; do
      echo "codegen: $t"
      (cd maple/codegen && "$LUNE" run "$(basename "$t")") || status=$?
    done
  else
    echo "FAIL: lune not found; codegen checks cannot run" >&2
    status=1
  fi
fi

# R1-M1: Maple Rust workspace — build + tests (binary built from this tree).
# cargo comes from PATH or Mint's bootstrap (docs/MINT/tools/env.sh).
if [ -f Cargo.toml ]; then
  if ! command -v cargo >/dev/null 2>&1 && [ -f docs/MINT/tools/env.sh ]; then
    # shellcheck disable=SC1091
    source docs/MINT/tools/env.sh
  fi
  if command -v cargo >/dev/null 2>&1; then
    echo "-- rust workspace (cargo) --"
    # Local offline vendor (D037): reuse Mint's vendor tree when this sandbox
    # has one; untracked (git-ignored), so CI keeps using crates.io.
    if [ ! -f .cargo/config.toml ] && [ -d docs/MINT/.cargo/vendor ]; then
      mkdir -p .cargo
      cat > .cargo/config.toml <<'VENDORCFG'
[source.crates-io]
replace-with = "mint-vendored"

[source.mint-vendored]
directory = "docs/MINT/.cargo/vendor"

[net]
offline = true
VENDORCFG
      echo "created .cargo/config.toml (offline vendor -> docs/MINT/.cargo/vendor)"
    fi
    cargo build --workspace --locked || status=$?
    cargo test --workspace --lib --bins --tests --no-fail-fast --locked || status=$?
  else
    echo "FAIL: cargo not found; rust workspace cannot build" >&2
    status=1
  fi
fi

# Generated-file freshness: ROUND_SUMMARY.md must match DECISIONS.md
# (ROUND1_PLAN rule 4; F-03 — wrong id or title fails here too).
echo "-- round-summary freshness --"
bash scripts/gen-round-summary.sh --check || status=$?

# Mutation self-tests: each new check must be shown able to fail.
if compgen -G "scripts/*selftest*" > /dev/null; then
  echo "-- mutation self-tests --"
  for s in scripts/*selftest*; do
    [[ "$s" == *.sh ]] || continue
    echo "selftest: $s"
    bash "$s" || status=$?
  done
fi

# D047: the gate itself must leave the tracked tree clean — a check that
# mutated a tracked file (or a stale Cargo.lock) fails here.
echo "-- tracked tree clean after gate --"
bash scripts/check-clean-tree.sh || status=$?

echo
echo "GATE EXIT=$status"
if [ "$status" -ne 0 ] && [ "${GITHUB_ACTIONS:-}" = "true" ]; then
  # Surface the failing section where the API can read it (log artifacts
  # may be unreachable from restricted networks).
  echo "::error title=Maple gate::GATE EXIT=$status"
fi
exit "$status"
