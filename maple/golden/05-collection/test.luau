-- Golden test r5-collection (O-07, O-18/D034): tagging creates one entity
-- per Instance holding InstanceRef + the Maple tag component X; untagging
-- removes X but keeps the entity; re-tagging reuses it; destroying the
-- Instance despawns it.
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
local X = world:component()
local cs = Harness.fakeCollectionService()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { X = X, collectionService = cs })

local part = cs:getInstance("Tool1")
cs:AddTag(part, "X")
local e = bundle.binding:entityFor(part, "X")
check("r5 tagged instance has an entity", e ~= nil and world:contains(e))
check("r5 InstanceRef stored", world:get(e, Binding.InstanceRef) == part)
check("r5 tag component X set on add", world:has(e, X))

-- pre-existing entity is looked up, not recreated (O-07)
local again = bundle.binding:entityFor(part, "X")
check("r5 lookup-or-create stable", again == e)

-- query matches while tagged
local seen = 0
for _ in world:query(X) do
	seen += 1
end
check("r5 query sees the tagged entity", seen == 1)

-- O-18: untag removes the Maple tag component; the entity survives
cs:RemoveTag(part, "X")
check("r5 untag keeps the entity", world:contains(e))
check("r5 untag removes X", not world:has(e, X))
seen = 0
for _ in world:query(X) do
	seen += 1
end
check("r5 query misses after untag", seen == 0)

-- O-18: re-tagging reuses the SAME entity and restores X
cs:AddTag(part, "X")
check("r5 re-tag reuses the entity", bundle.binding:entityFor(part, "X") == e)
check("r5 re-tag restores X", world:has(e, X))

-- O-18: destroying the Instance despawns the entity (D034 detection)
part.inDataModel = false
cs:GetInstanceRemovedSignal("X"):fire(part) -- fires on destroy too (docs)
part.Destroying:fire()
check("r5 destroy despawns", not world:contains(e))

print(failures == 0 and "r5 PASS" or `r5 FAILURES: {failures}`)
if failures > 0 then
	error("r5 failed", 0)
end
