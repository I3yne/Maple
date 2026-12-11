-- Golden test 14-entity: creation/composition/despawn run against the
-- default world; get/has observe the mid-handler state; despawn removes the
-- entity (contains is generation-aware, Q7).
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
local Position = world:component()
local Hostile = world:component()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Position = Position, Hostile = Hostile })
rs:fire("Heartbeat", 0.016)

local res = bundle.sink.result
check("14 get saw the set value", res.p ~= nil and res.p.x == 1 and res.p.y == 2, tostring(res.p and res.p.x))
check("14 has saw the added tag before remove", res.hostile == true, tostring(res.hostile))
check("14 despawned bullet", not world:contains(res.bullet))
check("14 despawned slime", not world:contains(res.slime))

print(failures == 0 and "14 PASS" or `14 FAILURES: {failures}`)
if failures > 0 then
	error("14 failed", 0)
end
