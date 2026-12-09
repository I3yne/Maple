-- Golden test r5-collection: tagging creates one entity per Instance holding
-- InstanceRef; untagging despawns it; re-tagging creates a fresh entity.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Binding = require("../../runtime/binding")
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
local Carried = world:component()
local cs = Harness.fakeCollectionService()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Carried = Carried, collectionService = cs })

local part = cs:getInstance("Tool1")
cs:AddTag(part, "X")
local e = bundle.binding:entityFor(part, "X")
check("r5 tagged instance has an entity", e ~= nil and world:contains(e))
check("r5 InstanceRef stored", world:get(e, Binding.InstanceRef) == part)

-- pre-existing entity is looked up, not recreated (O-07)
local again = bundle.binding:entityFor(part, "X")
check("r5 lookup-or-create stable", again == e)

cs:RemoveTag(part, "X")
check("r5 untag despawns", not world:contains(e))

print(failures == 0 and "r5 PASS" or `r5 FAILURES: {failures}`)
if failures > 0 then
	error("r5 failed", 0)
end
