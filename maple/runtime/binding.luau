--!strict
-- Maple Instance binding for @collection / @linked (Round 0 M4 prototype).
--
-- Justifies itself by O-07 (owner): when an Instance gets the CollectionService
-- tag, LOOK UP whether an entity already exists for that Instance; create one
-- ONLY if not. The Instance is stored in the built-in Maple component
-- `InstanceRef` (decision D010 — checked against Roblox globals and the
-- component-name = type-name rule).
--
-- Tested against a FAKE CollectionService (hand-made fixture); real Roblox
-- behaviour is an owner check (R0-xx), not verified here.

local jecs = require("../../vendor/jecs/src/jecs")

local Binding = {}
Binding.__index = Binding

-- Built-in component (D010). Created lazily per world on first use.
Binding.InstanceRef = nil :: any

export type Binding = typeof(setmetatable({} :: {
	world: any,
	collectionService: any,
	byInstance: { [any]: number },
	onEntity: ((inst: any) -> number)?,
	_tagConnections: { any },
}, Binding))

local function instanceRef(world: any): any
	if not Binding.InstanceRef then
		Binding.InstanceRef = world:component()
	end
	return Binding.InstanceRef
end

function Binding.new(world: any, collectionService: any, opts: { onEntity: ((inst: any) -> number)? }?): Binding
	local self = setmetatable({}, Binding)
	self.world = world
	self.collectionService = collectionService
	self.byInstance = {}
	self.onEntity = opts and opts.onEntity or nil
	self._tagConnections = {}
	instanceRef(world)
	return self
end

-- Reverse index: entity holding InstanceRef for this instance, if any.
function Binding:find(inst: any): number?
	local existing = self.byInstance[inst]
	if existing and self.world:contains(existing) then
		return existing
	end
	return nil
end

-- The O-07 lookup-or-create rule.
function Binding:entityFor(inst: any, _tag: string): number
	local found = self:find(inst)
	if found then
		return found
	end
	local e: number
	if self.onEntity then
		e = self.onEntity(inst)
	else
		e = self.world:entity()
	end
	self.world:set(e, instanceRef(self.world), inst)
	self.byInstance[inst] = e
	return e
end

-- Register an entity that already holds the Instance (pre-existing mapping).
function Binding:adopt(inst: any, e: number)
	self.world:set(e, instanceRef(self.world), inst)
	self.byInstance[inst] = e
end

-- Round 1 semantics (test T4): untagging despawns the bound entity. Kept as a
-- method so the generated code decides the policy per construct.
function Binding:release(inst: any)
	local e = self:find(inst)
	if e then
		self.byInstance[inst] = nil
		self.world:delete(e)
	end
end

-- Wire a tag: for every currently-tagged Instance, entityFor(...); future
-- adds call entityFor; future removes call release.
function Binding:bindTag(tag: string)
	local cs = self.collectionService
	for _, inst in cs:GetTagged(tag) do
		self:entityFor(inst, tag)
	end
	-- Signal names follow the CollectionService API shape (hand-made fixture in
	-- tests; real-Studio verification is an owner check — labelled unverified).
	cs:GetInstanceAddedSignal(tag):Connect(function(inst: any)
		self:entityFor(inst, tag)
	end)
	cs:GetInstanceRemovedSignal(tag):Connect(function(inst: any)
		self:release(inst)
	end)
end

return Binding
