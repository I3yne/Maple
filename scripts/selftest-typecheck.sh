#!/usr/bin/env bash
# R1b-M3: zero-new-findings gate for `luau-lsp analyze --flag:LuauSolverV2=true`.
#
# Scope (TYPECHECK.md): the real output of every golden (Lune target), the
# Roblox-target golden output, and the built example (Roblox target, with a
# rojo sourcemap). Findings are keyed as <normalized-file> | <kind> | <message>
# (line/column and sourcemap instance paths stripped, so line drift from
# codegen changes is not a "new finding"). The key set must EQUAL
# docs/maple/typecheck-allowlist.txt: a new key fails, a stale key fails too
# (the allowlist must be regenerated when a finding disappears).
#
# Excluded from the key set, classified in TYPECHECK.md:
#   - *.test.luau + golden_harness.luau  (test scaffolding: getfenv, shims)
#   - any path under vendor/            (vendored jecs/signalplus baseline)
#   - runtime/tests/                    (copied Mint runtime self-tests)
#
# Tool policy D046/D047: MAPLE_LUAU_LSP/ MAPLE_ROJO env -> PATH ->
# docs/MINT/tools; missing + MAPLE_REQUIRE_TOOLS=1 = fail, missing otherwise
# = loud skip (plain `cargo test` CI jobs have no luau-lsp).
#
# Usage: selftest-typecheck.sh [--update]   (--update rewrites the allowlist)
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -f docs/MINT/tools/env.sh ]; then
  # shellcheck disable=SC1091
  source docs/MINT/tools/env.sh
fi

UPDATE=0
if [ "${1:-}" = "--update" ]; then
  UPDATE=1
fi

lookup() { # $1=env var name, $2=tool name, $3=repo-relative fallback
  local v="${!1:-}"
  if [ -n "$v" ] && [ -x "$v" ]; then printf '%s' "$v"; return 0; fi
  if command -v "$2" >/dev/null 2>&1; then command -v "$2"; return 0; fi
  if [ -x "$3" ]; then printf '%s' "$3"; return 0; fi
  return 1
}

if ! LSP="$(lookup MAPLE_LUAU_LSP luau-lsp docs/MINT/tools/luau-lsp)"; then
  if [ "${MAPLE_REQUIRE_TOOLS:-0}" = "1" ]; then
    echo "FAIL: luau-lsp not found (MAPLE_REQUIRE_TOOLS=1)" >&2
    exit 1
  fi
  echo "SKIP: luau-lsp not found — typecheck gate not run (D046 loud skip)"
  exit 0
fi
if ! ROJO="$(lookup MAPLE_ROJO rojo docs/MINT/tools/rojo)"; then
  if [ "${MAPLE_REQUIRE_TOOLS:-0}" = "1" ]; then
    echo "FAIL: rojo not found (MAPLE_REQUIRE_TOOLS=1)" >&2
    exit 1
  fi
  echo "SKIP: rojo not found — typecheck gate not run (D046 loud skip)"
  exit 0
fi
DEFS=docs/MINT/spikes/analyze/globalTypes.d.luau
if [ ! -f "$DEFS" ]; then
  if [ "${MAPLE_REQUIRE_TOOLS:-0}" = "1" ]; then
    echo "FAIL: definitions file missing: $DEFS" >&2
    exit 1
  fi
  echo "SKIP: $DEFS missing — typecheck gate not run"
  exit 0
fi

ALLOWLIST=docs/maple/typecheck-allowlist.txt
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# --- outputs (regenerate if missing: standalone runs after a clean clone) ---
if ! compgen -G "maple/codegen/real-output/*.luau" >/dev/null; then
  echo "real-output missing — running codegen goldens first"
  cargo test -p maple-core --test codegen_goldens --locked >/dev/null
fi

# 1) Lune-target golden output.
"$LSP" analyze --flag:LuauSolverV2=true --definitions "$DEFS" \
  maple/codegen/real-output/*.luau >"$WORK/lune.log" 2>&1 || true

# 2) Example (Roblox target): build, sourcemap, analyze.
cargo run -q -p maple-cli --locked -- build examples/first-game/main.mple \
  -o examples/first-game/out >/dev/null
( cd examples/first-game && "$ROJO" sourcemap default.project.json \
    -o "$WORK/fg-sourcemap.json" >/dev/null )
( cd examples/first-game && "$LSP" analyze --platform=roblox \
    --flag:LuauSolverV2=true --definitions "../../$DEFS" \
    --sourcemap "$WORK/fg-sourcemap.json" \
    $(find out -name '*.luau') >"$WORK/example.log" 2>&1 || true )

# 3) Roblox-target golden output: needs the runtime/vendor as a real build
#    emits them (D049 rewrites) plus a sourcemap — reuse the example's
#    rewritten assets (same Maple/Vendor sibling layout).
GB=maple/codegen
rm -rf "$GB/real-output-roblox/maple/runtime" "$GB/real-output-roblox/vendor"
cp -r examples/first-game/out/maple/runtime "$GB/real-output-roblox/maple/runtime"
cp -r examples/first-game/out/vendor "$GB/real-output-roblox/vendor"
( cd "$GB" && "$ROJO" sourcemap roblox.project.json -o "$WORK/rb-sourcemap.json" >/dev/null )
( cd "$GB" && "$LSP" analyze --platform=roblox \
    --flag:LuauSolverV2=true --definitions "../../$DEFS" \
    --sourcemap "$WORK/rb-sourcemap.json" \
    $(find real-output-roblox/maple -name '*.luau' | grep -v '/runtime/tests/') \
    >"$WORK/rb.log" 2>&1 || true )

# --- normalize -> key set -------------------------------------------------
# luau-lsp prints each diagnostic once; with a sourcemap it may repeat them
# with a ` [game/...]` instance annotation — strip both variants, dedupe.
# Paths are rebased per run (repo root / project root / cwd), so normalize
# every known form to GOLDEN/ EXAMPLE/ VENDOR/ before comparing.
normalize() {
  sed -E \
    -e 's/ \[game\/[^]]*\]//g' \
    -e 's/\([0-9]+,[0-9]+\)//g' \
    -e 's#^maple/codegen/real-output-roblox/maple/#GOLDEN/#' \
    -e 's#^real-output-roblox/maple/#GOLDEN/#' \
    -e 's#^maple/codegen/real-output/#GOLDEN/#' \
    -e 's#^examples/first-game/out/maple/#EXAMPLE/#' \
    -e 's#^out/maple/#EXAMPLE/#' \
    -e 's#.*/vendor/#VENDOR/#' \
    -e 's#^vendor/#VENDOR/#' \
    "$1" \
  | grep -E '^(GOLDEN|EXAMPLE|VENDOR)/[^ ]+: [A-Za-z]+: ' \
  | grep -vE '\.test\.luau|golden_harness\.luau|/runtime/tests/' \
  | sort -u || true
}
normalize "$WORK/lune.log" >"$WORK/k1"
normalize "$WORK/example.log" >"$WORK/k2"
normalize "$WORK/rb.log" >"$WORK/k3"
cat "$WORK/k1" "$WORK/k2" "$WORK/k3" | sort -u >"$WORK/current"

if [ "$UPDATE" = "1" ]; then
  mkdir -p "$(dirname "$ALLOWLIST")"
  cp "$WORK/current" "$ALLOWLIST"
  echo "typecheck allowlist updated: $ALLOWLIST ($(wc -l <"$ALLOWLIST") keys)"
  exit 0
fi

if [ ! -f "$ALLOWLIST" ]; then
  echo "FAIL: $ALLOWLIST missing — run scripts/selftest-typecheck.sh --update" >&2
  exit 1
fi

new_keys="$(comm -23 "$WORK/current" "$ALLOWLIST" || true)"
stale_keys="$(comm -13 "$WORK/current" "$ALLOWLIST" || true)"
if [ -n "$new_keys" ] || [ -n "$stale_keys" ]; then
  echo "FAIL: typecheck findings differ from $ALLOWLIST" >&2
  if [ -n "$new_keys" ]; then
    echo "--- new findings (fix the codegen/runtime, or justify in TYPECHECK.md) ---" >&2
    echo "$new_keys" >&2
  fi
  if [ -n "$stale_keys" ]; then
    echo "--- stale allowlist keys (finding gone — regenerate with --update) ---" >&2
    echo "$stale_keys" >&2
  fi
  exit 1
fi

# --- mutation: the check must be able to fail ------------------------------
printf 'GOLDEN/99-mutation.luau | TypeError: synthetic mutation\n' >"$WORK/bogus"
cat "$WORK/current" "$WORK/bogus" | sort -u >"$WORK/mutated"
if comm -23 "$WORK/mutated" "$ALLOWLIST" | grep -q .; then
  echo "ok: mutation detected (synthetic finding would fail the gate)"
else
  echo "FAIL: mutation NOT detected — comparison is broken" >&2
  exit 1
fi

echo "typecheck: $(wc -l <"$ALLOWLIST") allowlisted findings, no new findings (SolverV2)"
