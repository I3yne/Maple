--!strict
-- O-12 on the REAL compiler output (R1-M4): checkLines over every golden's
-- emitted module (maple/codegen/real-output/*.luau, written by
-- `cargo test -p maple-core --test codegen_goldens`), plus a mutation
-- self-test proving the check still rejects a shifted line. Invoked from
-- the Rust test so the gate's section order does not matter; cwd =
-- maple/codegen.
local Harness = require("./golden_harness")
local fs = require("@lune/fs")

local failures = 0
local checked = 0
for _, name in fs.readDir("../golden") do
	local input = `../golden/{name}/input.mple`
	local real = `./real-output/{name}.luau`
	if fs.isFile(input) then
		if not fs.isFile(real) then
			failures += 1
			print(`FAIL line-correspondence-real {name} :: missing {real} (run cargo test -p maple-core --test codegen_goldens)`)
		else
			checked += 1
			local ok, err = Harness.checkLines(input, real)
			if ok then
				print(`ok   line-correspondence-real {name}`)
			else
				failures += 1
				print(`FAIL line-correspondence-real {name} :: {err}`)
			end
		end
	end
end

-- Roblox-target pass (M1, O-23): the same check over the Roblox-target
-- emission (`real-output-roblox/maple/`, written by the goldens test's
-- second pass). Present only after that pass ran.
local robloxDir = "./real-output-roblox/maple"
if fs.isDir(robloxDir) then
	for _, name in fs.readDir("../golden") do
		local input = `../golden/{name}/input.mple`
		local real = `{robloxDir}/{name}.luau`
		if fs.isFile(input) then
			if not fs.isFile(real) then
				failures += 1
				print(`FAIL line-correspondence-roblox {name} :: missing {real}`)
			else
				checked += 1
				local ok, err = Harness.checkLines(input, real)
				if ok then
					print(`ok   line-correspondence-roblox {name}`)
				else
					failures += 1
					print(`FAIL line-correspondence-roblox {name} :: {err}`)
				end
			end
		end
	end
end

-- Mutation self-test: blanking a logic line of an emitted module must fail.
if fs.isFile("./real-output/01-schedule.luau") then
	local good = fs.readFile("./real-output/01-schedule.luau")
	local lines = {}
	for line in (good .. "\n"):gmatch("(.-)\n") do
		table.insert(lines, line)
	end
	-- line 12 is `events:post(...)` (input logic line 12)
	lines[12] = ""
	fs.writeFile("./real-output/01-schedule.mutated.luau", table.concat(lines, "\n"))
	local ok = Harness.checkLines("../golden/01-schedule/input.mple", "./real-output/01-schedule.mutated.luau")
	fs.removeFile("./real-output/01-schedule.mutated.luau")
	if ok then
		failures += 1
		print("FAIL mutation self-test: blanked logic line was accepted")
	else
		print("ok   mutation self-test: blanked logic line rejected")
	end
end

print(failures == 0 and `LINE-CORRESPONDENCE-REAL PASS ({checked} goldens)` or `LINE-CORRESPONDENCE-REAL FAILURES: {failures}`)
if failures > 0 then
	error("real-output line correspondence failed", 0)
end
