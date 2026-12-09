-- Golden test r3-queries: the query loop visits every Health entity once per
-- tick and mutates stored values in place.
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
local Health = world:component()
local e1, e2, e3 = world:entity(), world:entity(), world:entity()
world:set(e1, Health, 10)
world:set(e2, Health, 10)
world:set(e3, Health, 5)

local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Health = Health })
rs:fire("Heartbeat", 0.016)

check("r3 all health decremented", world:get(e1, Health) == 9 and world:get(e2, Health) == 9 and world:get(e3, Health) == 4,
	`{world:get(e1, Health)}, {world:get(e2, Health)}, {world:get(e3, Health)}`)
check("r3 entities keep their components", world:contains(e1) and world:contains(e2) and world:contains(e3))

rs:fire("Heartbeat", 0.016)
check("r3 second tick decrements again", world:get(e1, Health) == 8, tostring(world:get(e1, Health)))

print(failures == 0 and "r3 PASS" or `r3 FAILURES: {failures}`)
if failures > 0 then
	error("r3 failed", 0)
end
