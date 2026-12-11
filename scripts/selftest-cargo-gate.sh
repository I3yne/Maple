#!/usr/bin/env bash
# Mutation self-test for the R1-M1 cargo gate section: a workspace with a
# failing test MUST make `cargo test --workspace ...` report failure (the
# same flags the gate uses), and this repository's own workspace must pass.
set -uo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
if ! command -v cargo >/dev/null 2>&1; then
  # shellcheck disable=SC1091
  source docs/MINT/tools/env.sh 2>/dev/null || true
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "selftest-cargo-gate: SKIP (cargo not found)" >&2
  exit 0
fi

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/src"
cat > "$WORK/Cargo.toml" <<'EOF'
[package]
name = "gate-selftest"
version = "0.0.0"
edition = "2021"
EOF
cat > "$WORK/src/lib.rs" <<'EOF'
#[cfg(test)]
mod tests {
    #[test]
    fn deliberately_fails() {
        panic!("mutation: this test must fail");
    }
}
EOF
if (cd "$WORK" && cargo test --workspace --lib --bins --tests --no-fail-fast --quiet >/dev/null 2>&1); then
  echo "selftest-cargo-gate: FAIL (broken workspace's cargo test passed)" >&2
  exit 1
fi
echo "selftest-cargo-gate: broken workspace rejected OK"

# D047: mirror the gate's flags (--locked) so a stale Cargo.lock fails
# here too. No --locked above: the throwaway workspace has no lockfile.
cargo test --workspace --lib --bins --tests --no-fail-fast --locked --quiet >/dev/null 2>&1 || {
  echo "selftest-cargo-gate: FAIL (this workspace should pass; run plain cargo test for the real error)" >&2
  exit 1
}
echo "selftest-cargo-gate: real workspace passes OK"
echo "SELFTEST PASS"
