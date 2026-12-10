-- Golden test r12-signal: the OnChange hook fires once per set; in-place
-- mutation of the stored table fires nothing (Q9).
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
local e = world:entity()
world:set(e, Health, { hp = 10 })

local changes = {}
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Health = Health, changes = changes })

rs:fire("Heartbeat", 0.016) -- handler does Health.set(e, hp+1) -> OnChange
check("r12 hook fired once", #changes == 1, tostring(#changes))
check("r12 hook saw the new value", #changes == 1 and changes[1].hp == 11, tostring(changes[1] and changes[1].hp))

-- in-place mutation (Q9): write a field on the stored table, no set()
local stored = world:get(e, Health)
stored.hp = 999
check("r12 in-place mutation fires nothing", #changes == 1, tostring(#changes))

print(failures == 0 and "r12 PASS" or `r12 FAILURES: {failures}`)
if failures > 0 then
	error("r12 failed", 0)
end
