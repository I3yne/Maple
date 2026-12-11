--!strict
-- O-12 line-correspondence gate: every golden's expected.luau must keep its
-- input's logic lines on the same line numbers (method + exemptions:
-- docs/maple/CODEGEN_NOTES.md §Line correspondence). Runs from
-- scripts/check-all.sh via its maple/codegen/*.test.luau section (cwd =
-- maple/codegen).
local Harness = require("./golden_harness")
local fs = require("@lune/fs")

local failures = 0
for _, name in fs.readDir("../golden") do
	local input = `../golden/{name}/input.mple`
	local expected = `../golden/{name}/expected.luau`
	if fs.isFile(input) and fs.isFile(expected) then
		local ok, err = Harness.checkLines(input, expected)
		if ok then
			print(`ok   line-correspondence {name}`)
		else
			failures += 1
			print(`FAIL line-correspondence {name} :: {err}`)
		end
	end
end

print(failures == 0 and "LINE-CORRESPONDENCE PASS" or `LINE-CORRESPONDENCE FAILURES: {failures}`)
if failures > 0 then
	error("line correspondence failed", 0)
end
