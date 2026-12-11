-- Golden test r1-schedule: declared phase order runs Update before Late;
-- each tick emits Tick(1), Tick(2) in that order; a reader sees every tick.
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
local reader = bundle.events:reader("Tick", "r1")

rs:fire("Heartbeat", 0.016)
local ids = {}
for ev in reader:iter() do
	table.insert(ids, ev.id)
end
check("r1 one tick emits 1 then 2 in phase order", table.concat(ids, ",") == "1,2", table.concat(ids, ","))

rs:fire("Heartbeat", 0.016)
ids = {}
for ev in reader:iter() do
	table.insert(ids, ev.id)
end
check("r1 second tick appends 1,2", table.concat(ids, ",") == "1,2", table.concat(ids, ","))

print(failures == 0 and "r1 PASS" or `r1 FAILURES: {failures}`)
if failures > 0 then
	error("r1 failed", 0)
end
