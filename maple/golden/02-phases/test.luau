-- Golden test r2-phases: within an event the declared phase order runs; each
-- event carries only its own phases; enable/disable is per phase at runtime.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./expected")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

local world = jecs.world()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, {})
local reader = bundle.events:reader("Tick", "r2")

rs:fire("Heartbeat", 0.016)
local ids = {}
for ev in reader:iter() do
	table.insert(ids, ev.id)
end
check("r2 Heartbeat runs First then Second only", table.concat(ids, ",") == "10,20", table.concat(ids, ","))

rs:fire("Stepped", 0.016)
ids = {}
for ev in reader:iter() do
	table.insert(ids, ev.id)
end
check("r2 Stepped runs its own phase only", table.concat(ids, ",") == "30", table.concat(ids, ","))

-- runtime disable (compiler emits the same call for @disabled-style uses)
bundle.scheduler:disable("Second")
rs:fire("Heartbeat", 0.016)
ids = {}
for ev in reader:iter() do
	table.insert(ids, ev.id)
end
check("r2 disabled phase is skipped", table.concat(ids, ",") == "10", table.concat(ids, ","))

print(failures == 0 and "r2 PASS" or `r2 FAILURES: {failures}`)
if failures > 0 then
	error("r2 failed", 0)
end
