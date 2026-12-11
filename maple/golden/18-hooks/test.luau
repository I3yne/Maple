-- Golden test 18-hooks: add/remove hooks fire with values; construct fires
-- for the compiled entity statement; destroy fires immediately before the
-- explicit despawn; nothing fires for raw world:entity() (D022 scope).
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
local Hostile = world:component()
local adds, removes, constructs, destroys = {}, {}, {}, {}
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, {
	Health = Health, Hostile = Hostile,
	adds = adds, removes = removes, constructs = constructs, destroys = destroys,
})

-- raw world:entity() is OUTSIDE D022 scope: no construct fires for it
local raw = world:entity()
world:set(raw, Health, 5)
world:remove(raw, Health)
check("18 raw entity: no construct/destroy", #constructs == 0 and #destroys == 0,
	`{#constructs}/{#destroys}`)
check("18 add hook saw raw entity with value", #adds == 1 and adds[1].e == raw and adds[1].hp == 5,
	tostring(#adds))
check("18 remove hook saw raw entity", #removes == 1 and removes[1] == raw, tostring(#removes))

rs:fire("Heartbeat", 0.016)
check("18 construct fired for compiled entity", #constructs == 1, tostring(#constructs))
check("18 destroy fired before despawn", #destroys == 1 and destroys[1] == constructs[1], tostring(#destroys))
check("18 goblin despawned", not world:contains(constructs[1]))
check("18 add hook also saw the goblin's Health", #adds == 2 and adds[2].hp == 100, tostring(#adds))

print(failures == 0 and "18 PASS" or `18 FAILURES: {failures}`)
if failures > 0 then
	error("18 failed", 0)
end
