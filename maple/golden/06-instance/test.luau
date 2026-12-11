-- Golden test r6-instance: InstanceRef is the single Instance channel; a
-- pre-existing entity holding the Instance is adopted (look up first, O-07).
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
local Holder = world:component()
local Y = world:component() -- the Maple tag for @collection tag Y (D034)
local cs = Harness.fakeCollectionService()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Holder = Holder, Y = Y, collectionService = cs })

-- entity already holds the Instance (the @linked case): adopt, don't recreate
local part = cs:getInstance("Base")
local holder = world:entity()
world:set(holder, Holder, true)
bundle.binding:adopt(part, holder)
local got = bundle.binding:entityFor(part, "Y")
check("r6 linked entity adopted", got == holder)
check("r6 InstanceRef readable", world:get(holder, Binding.InstanceRef) == part)

-- O-18/D034: destroying the linked Instance despawns the adopted entity
part.inDataModel = false
part.Destroying:fire()
check("r6 destroy despawns the adopted entity", not world:contains(holder))

print(failures == 0 and "r6 PASS" or `r6 FAILURES: {failures}`)
if failures > 0 then
	error("r6 failed", 0)
end
