--!strict
-- Maple Instance binding for @collection / @linked (Round 0 M4 prototype).
--
-- Justifies itself by O-07 (owner): when an Instance gets the CollectionService
-- tag, LOOK UP whether an entity already exists for that Instance; create one
-- ONLY if not. The Instance is stored in the built-in Maple component
-- `InstanceRef` (decision D010 — checked against Roblox globals and the
-- component-name = type-name rule).
--
-- O-18 (ROUND0_INPUTS §9, decision D034): untagging removes the Maple tag
-- component from the entity (the entity survives); the entity is despawned
-- only when the Instance itself is destroyed (detected via `Instance.Destroying`,
-- connected once per bound instance). `GetInstanceRemovedSignal` fires both on
-- RemoveTag and on DataModel exit (official CollectionService docs, fetched
-- 2026-12-09), so the removed callback checks `IsDescendantOf(game)`: still a
-- descendant => genuine untag; otherwise leave the tag component alone (the
-- tag is still on the instance; Destroying handles destruction).
--
-- Tested against a FAKE CollectionService (hand-made fixture); real Roblox
-- behaviour is an owner check (R1-02), not verified here.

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
	_tagComponents: { [string]: any },
	_destroyWired: { [any]: boolean },
}, Binding))

local function instanceRef(world: any): any
	if not Binding.InstanceRef then
		Binding.InstanceRef = world:component()
	end
	return Binding.InstanceRef
end

function Binding.new(world: any, collectionService: any, opts: { onEntity: ((inst: any) -> number)? }?): Binding
	-- Literal init with an explicit cast (M3 typecheck fix): same
	-- new-solver reason as Observer.new/Scheduler.new.
	local self: Binding = setmetatable(
		{
			world = world,
			collectionService = collectionService,
			byInstance = {},
			onEntity = opts and opts.onEntity or nil,
			_tagConnections = {},
			_tagComponents = {},
			_destroyWired = {},
		} :: {
			world: any,
			collectionService: any,
			byInstance: { [any]: number },
			onEntity: ((inst: any) -> number)?,
			_tagConnections: { [any]: any },
			_tagComponents: { [any]: any },
			_destroyWired: { [any]: boolean },
		},
		Binding
	)
	instanceRef(world)
	return self
end

-- Reverse index: entity holding InstanceRef for this instance, if any.
function Binding.find(self: Binding, inst: any): number?
	local existing = self.byInstance[inst]
	if existing and self.world:contains(existing) then
		return existing
	end
	return nil
end

-- The O-07 lookup-or-create rule.
function Binding.entityFor(self: Binding, inst: any, _tag: string): number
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
	self:_wireDestroy(inst)
	return e
end

-- Register an entity that already holds the Instance (pre-existing mapping).
function Binding.adopt(self: Binding, inst: any, e: number)
	self.world:set(e, instanceRef(self.world), inst)
	self.byInstance[inst] = e
	self:_wireDestroy(inst)
end

-- D034: despawn the bound entity when the Instance itself is destroyed.
-- Connected once per instance; order vs the removed signal does not matter
-- (both callbacks tolerate either order).
function Binding._wireDestroy(self: Binding, inst: any)
	if self._destroyWired[inst] then
		return
	end
	self._destroyWired[inst] = true
	inst.Destroying:Connect(function()
		local e = self.byInstance[inst]
		if e and self.world:contains(e) then
			self.world:delete(e)
		end
		self.byInstance[inst] = nil
	end)
end

-- O-18: genuine untag => remove the Maple tag component; the entity survives
-- (it still holds InstanceRef; re-tagging reuses it — lookup-or-create, O-07).
-- `comp` is the Maple tag component `bindTag` was given for this Roblox tag.
function Binding.untag(self: Binding, inst: any, comp: any)
	local e = self:find(inst)
	if e and comp then
		self.world:remove(e, comp)
	end
end

-- Wire a tag: for every currently-tagged Instance, entityFor(...); future
-- adds call entityFor; future removes apply the O-18 policy. `comp` is the
-- Maple tag component generated for this @collection tag (same name; D034).
function Binding.bindTag(self: Binding, tag: string, comp: any)
	assert(comp ~= nil, "bindTag: the Maple tag component is required (O-18)")
	local cs = self.collectionService
	self._tagComponents[tag] = comp
	for _, inst in cs:GetTagged(tag) do
		local e = self:entityFor(inst, tag)
		self.world:add(e, comp) -- tag semantics: add is idempotent (probe D035)
	end
	-- Signal names follow the CollectionService API shape (hand-made fixture in
	-- tests; real-Studio verification is an owner check — labelled unverified).
	cs:GetInstanceAddedSignal(tag):Connect(function(inst: any)
		local e = self:entityFor(inst, tag)
		self.world:add(e, comp) -- fires `added` once; re-lookup is a no-op
	end)
	cs:GetInstanceRemovedSignal(tag):Connect(function(inst: any)
		-- Fires on RemoveTag AND on DataModel exit (official docs): only a
		-- genuine untag (still a descendant) removes the Maple tag component.
		if inst:IsDescendantOf(game) then
			self:untag(inst, comp)
		end
	end)
end

return Binding
