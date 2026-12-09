-- Golden test r4-exclusions: entities with the excluded term are skipped.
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
local Frozen = world:component()
local plain = world:entity()
local frozen = world:entity()
world:set(plain, Health, 10)
world:set(frozen, Health, 10)
world:set(frozen, Frozen, {})

local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Health = Health, Frozen = Frozen })
rs:fire("Heartbeat", 0.016)

check("r4 included entity decremented", world:get(plain, Health) == 9, tostring(world:get(plain, Health)))
check("r4 excluded entity untouched", world:get(frozen, Health) == 10, tostring(world:get(frozen, Health)))

print(failures == 0 and "r4 PASS" or `r4 FAILURES: {failures}`)
if failures > 0 then
	error("r4 failed", 0)
end
