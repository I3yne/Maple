-- Golden test r11-events: each reader site consumes every posted event
-- exactly once; rotation at the home tick retires old generations.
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
local consumed = {}
local bundle = Gen.build(world, rs, { consumed = consumed })

Gen.emitDamage(5)
Gen.emitDamage(7)
rs:fire("Heartbeat", 0.016) -- Update consumes 5,7; home tick rotates
check("r11 site consumed each event once", table.concat(consumed, ",") == "5,7", table.concat(consumed, ","))

Gen.emitDamage(9)
rs:fire("Heartbeat", 0.016)
check("r11 next generation consumed too", table.concat(consumed, ",") == "5,7,9", table.concat(consumed, ","))

print(failures == 0 and "r11 PASS" or `r11 FAILURES: {failures}`)
if failures > 0 then
	error("r11 failed", 0)
end
