-- Golden test 15-struct: the passing struct case — both entities come out
-- with exactly the template's components; the explicit set lands.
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
local Velocity = world:component()
local Health = world:component()
local Hostile = world:component()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, {
	Position = Position, Velocity = Velocity, Health = Health, Hostile = Hostile,
})
rs:fire("Heartbeat", 0.016)

local slime, slime2 = bundle.sink.result.slime, bundle.sink.result.slime2
check("15 slime has the full template",
	world:has(slime, Position) and world:has(slime, Velocity) and world:has(slime, Health) and world:has(slime, Hostile))
check("15 slime health set", world:get(slime, Health) == 150, tostring(world:get(slime, Health)))
check("15 slime2 has the full template",
	world:has(slime2, Position) and world:has(slime2, Velocity) and world:has(slime2, Health) and world:has(slime2, Hostile))
check("15 slime2 health from creation", world:get(slime2, Health) == 100, tostring(world:get(slime2, Health)))

print(failures == 0 and "15 PASS" or `15 FAILURES: {failures}`)
if failures > 0 then
	error("15 failed", 0)
end
