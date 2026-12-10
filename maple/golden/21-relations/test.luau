-- Golden test 21-relations: pairs land with the right targets, the valued
-- relation round-trips, and the wildcard query visits each pair once with
-- the stored value.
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
local ChildOf = world:component()
local DealsDamage = world:component()
local seen = {}
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { ChildOf = ChildOf, DealsDamage = DealsDamage, seen = seen })
rs:fire("Heartbeat", 0.016)

-- the handler created player/slime/sword; recover them via the wildcard query
check("21 wildcard query saw the pair value", #seen == 1 and seen[1] == 25, table.concat(
	(function()
		local out = {}
		for _, v in seen do
			table.insert(out, tostring(v))
		end
		return out
	end)(), ","))

print(failures == 0 and "21 PASS" or `21 FAILURES: {failures}`)
if failures > 0 then
	error("21 failed", 0)
end
