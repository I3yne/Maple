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
local function fakeInstance(name: string)
	return { ClassName = "Part", Name = name, GetAttributeChangedSignal = nil }
end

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
binding:bindTag("X") -- wire added/removed signals (O-07)

-- T1: tagging an Instance creates exactly one entity holding InstanceRef
local part = fakeInstance("Base")
cs:AddTag(part, "X")
local e1 = binding:entityFor(part, "X")
check("T1 entity exists for tagged instance", e1 ~= nil and world:contains(e1))
check("T1 InstanceRef stored", world:get(e1, Binding.InstanceRef) == part)

-- T2: tagging again / asking again returns the SAME entity (lookup-or-create)
cs:AddTag(part, "X") -- duplicate add is a no-op in the fake
local e2 = binding:entityFor(part, "X")
check("T2 lookup-or-create is stable", e1 == e2)

-- T3: a second instance gets its own entity
local other = fakeInstance("Other")
cs:AddTag(other, "X")
local e3 = binding:entityFor(other, "X")
check("T3 second instance, second entity", e3 ~= nil and e3 ~= e1)

-- T4: untagging despawns (or marks) — Round 1 semantics: entity is despawned
cs:RemoveTag(other, "X")
check("T4 untagged instance entity is gone", not world:contains(e3))

-- T5: pre-existing entity for an instance is reused (the owner's rule: look up
-- first, create only if not)
local part2 = fakeInstance("Pre")
local manual = world:entity()
world:set(manual, Binding.InstanceRef, part2)
binding:adopt(part2, manual)
local e4 = binding:entityFor(part2, "X")
check("T5 pre-existing entity adopted, not recreated", e4 == manual)

print(failures == 0 and "ALL BINDING TESTS PASSED" or `BINDING FAILURES: {failures}`)
if failures > 0 then
	error("binding tests failed", 0)
end
