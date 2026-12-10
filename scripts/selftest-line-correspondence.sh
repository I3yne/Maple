#!/usr/bin/env bash
# Mutation self-test for the O-12 line-correspondence check (B3d):
# a shifted or swapped expected.luau MUST make Harness.checkLines fail.
set -euo pipefail
cd "$(dirname "$0")/.."
source docs/MINT/tools/env.sh

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/maple/golden" "$WORK/maple/codegen"
cp maple/codegen/golden_harness.luau "$WORK/maple/codegen/"
cp maple/golden/03-queries/input.mple "$WORK/maple/golden/"
cp maple/golden/03-queries/expected.luau "$WORK/maple/golden/"
mkdir -p "$WORK/golden-src/17-rewrites"
cp maple/golden/17-rewrites/input.mple maple/golden/17-rewrites/expected.luau "$WORK/golden-src/17-rewrites/"

cat > "$WORK/run.luau" <<'LUAU'
local Harness = require("./maple/codegen/golden_harness")
local ok, err = Harness.checkLines("./maple/golden/input.mple", "./maple/golden/expected.luau")
if not ok then
	print("UNEXPECTED FAIL (original): " .. tostring(err))
	error("original golden must pass", 0)
end
print("ok   original passes")

-- mutation 1: shift a logic line down by inserting a blank before it
local fs = require("@lune/fs")
local src = fs.readFile("./maple/golden/expected.luau")
local shifted = src:gsub("\t\tfor e, hp in world:query%(Health%) do", "\n\t\tfor e, hp in world:query(Health) do", 1)
if shifted == src then
	error("mutation 1 did not apply", 0)
end
fs.writeFile("./maple/golden/expected.luau", shifted)
local ok2, err2 = Harness.checkLines("./maple/golden/input.mple", "./maple/golden/expected.luau")
if ok2 then
	error("mutation 1 (blank shift) must FAIL the check", 0)
end
print("ok   blank shift fails: " .. tostring(err2))

-- mutation 2: swap two distant logic lines with disjoint identifiers
-- (17-rewrites: the hp rewrite line vs the pos.x line)
fs.writeFile("./maple/golden/expected.luau", src)
local src17 = fs.readFile("./golden-src/17-rewrites/expected.luau")
local in17 = fs.readFile("./golden-src/17-rewrites/input.mple")
fs.writeFile("./maple/golden/input.mple", in17)
local lines = {}
for line in (src17 .. "\n"):gmatch("(.-)\n") do
	table.insert(lines, line)
end
local iHp, iPos
for i, l in lines do
	if l:find("hp = hp - 1", 1, true) then iHp = i end
	if l:find("pos.x += 1", 1, true) then iPos = i end
end
if not iHp or not iPos then
	error("mutation 2 anchors not found", 0)
end
lines[iHp], lines[iPos] = lines[iPos], lines[iHp]
fs.writeFile("./maple/golden/expected.luau", table.concat(lines, "\n"))
local ok3, err3 = Harness.checkLines("./maple/golden/input.mple", "./maple/golden/expected.luau")
if ok3 then
	error("mutation 2 (disjoint line swap) must FAIL the check", 0)
end
print("ok   disjoint swap fails: " .. tostring(err3))
print("SELFTEST PASS")
LUAU

(cd "$WORK" && lune run ./run.luau)
