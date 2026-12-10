-- Red-first test for maple/runtime/binding.luau (M4; O-07: @collection tag X
-- looks up the entity for an Instance and creates one only if absent; the
-- Instance lives in the built-in InstanceRef component).
-- FAKE CollectionService — hand-made fixture, not Roblox.
local jecs = require("../../../vendor/jecs/src/jecs")
local Binding = require("../../runtime/binding")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

-- hand-made fake instances + CollectionService

local function fakeSignal()
	local s = { fns = {} :: { (...any) -> () } }
	function s:Connect(fn: (...any) -> ())
		table.insert(self.fns, fn)
		return { Disconnect = function() end }
	end
	function s:fire(...: any)
		for _, fn in self.fns do
			fn(...)
		end
	end
	return s
end

-- O-18 (D034): instances carry `Destroying` and `IsDescendantOf` so the
-- binding can tell a genuine untag from an Instance that left the DataModel.
local function fakeInstance(name: string)
	local inst: any = { ClassName = "Part", Name = name, inDataModel = true }
	inst.Destroying = fakeSignal()
	function inst:IsDescendantOf(_game: any): boolean
		return self.inDataModel
	end
	return inst
end

local function fakeCollectionService()
	local svc = {
		tags = {} :: { [string]: { any } },
		added = {} :: { [string]: any },
		removed = {} :: { [string]: any },
	}
	function svc:GetInstanceAddedSignal(tag: string)
		if not self.added[tag] then
			self.added[tag] = fakeSignal()
		end
		return self.added[tag]
	end
	function svc:GetInstanceRemovedSignal(tag: string)
		if not self.removed[tag] then
			self.removed[tag] = fakeSignal()
		end
		return self.removed[tag]
	end
	function svc:AddTag(inst: any, tag: string)
		local list = self.tags[tag] or {}
		if not table.find(list, inst) then
			table.insert(list, inst)
			self.tags[tag] = list
			self:GetInstanceAddedSignal(tag):fire(inst)
		end
	end
	function svc:RemoveTag(inst: any, tag: string)
		local list = self.tags[tag] or {}
		local i = table.find(list, inst)
		if i then
			table.remove(list, i)
			self:GetInstanceRemovedSignal(tag):fire(inst)
		end
	end
	function svc:GetTagged(tag: string): { any }
		return self.tags[tag] or {}
	end
	return svc
end

local world = jecs.world()
local cs = fakeCollectionService()
local binding = Binding.new(world, cs, {
	onEntity = nil, -- optional factory; default world:entity()
})
local X = world:component() -- the Maple tag component for @collection tag X
binding:bindTag("X", X) -- wire added/removed signals (O-07, O-18)

-- T1: tagging an Instance creates exactly one entity holding InstanceRef
local part = fakeInstance("Base")
cs:AddTag(part, "X")
local e1 = binding:entityFor(part, "X")
check("T1 entity exists for tagged instance", e1 ~= nil and world:contains(e1))
check("T1 InstanceRef stored", world:get(e1, Binding.InstanceRef) == part)
check("T1 tag component set on add", world:has(e1, X))

-- T2: tagging again / asking again returns the SAME entity (lookup-or-create)
cs:AddTag(part, "X") -- duplicate add is a no-op in the fake
local e2 = binding:entityFor(part, "X")
check("T2 lookup-or-create is stable", e1 == e2)

-- T3: a second instance gets its own entity
local other = fakeInstance("Other")
cs:AddTag(other, "X")
local e3 = binding:entityFor(other, "X")
check("T3 second instance, second entity", e3 ~= nil and e3 ~= e1)

-- T4 (O-18): untagging REMOVES the Maple tag component; the entity survives
cs:RemoveTag(other, "X")
check("T4 untag keeps the entity", world:contains(e3))
check("T4 untag removes the tag component", not world:has(e3, X))

-- T6 (O-18): a DataModel exit without Destroying (plain unparent) keeps the
-- entity and its tag; Instance:Destroy() despawns the entity
local inst6 = fakeInstance("Doomed")
cs:AddTag(inst6, "X")
local e6 = binding:entityFor(inst6, "X")
inst6.inDataModel = false -- left the DataModel (removed signal fires)
cs:GetInstanceRemovedSignal("X"):fire(inst6)
check("T6 unparent keeps entity and tag", world:contains(e6) and world:has(e6, X))
inst6.Destroying:fire() -- Instance:Destroy()
check("T6 destroy despawns", not world:contains(e6))

-- T5: pre-existing entity for an instance is reused (the owner's rule: look up
-- first, create only if not)
local part2 = fakeInstance("Pre")
local manual = world:entity()
world:set(manual, Binding.InstanceRef, part2)
binding:adopt(part2, manual)
local e4 = binding:entityFor(part2, "X")
check("T5 pre-existing entity adopted, not recreated", e4 == manual)

-- T7 (O-18): re-tagging after an untag returns the SAME entity and restores
-- the tag component (the entity was never despawned)
cs:AddTag(other, "X")
local e7 = binding:entityFor(other, "X")
check("T7 re-tag returns the same entity", e7 == e3)
check("T7 re-tag restores the tag component", world:has(e3, X))

print(failures == 0 and "ALL BINDING TESTS PASSED" or `BINDING FAILURES: {failures}`)
if failures > 0 then
	error("binding tests failed", 0)
end
