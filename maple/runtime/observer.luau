--!strict
-- Maple multi-term observer: enter/leave for a query (Round 0 M4 prototype).
--
-- Justifies itself by Q9 (run): jecs has NO public multi-term observer —
-- `world.observer`/`observe`/`onenter` are nil and archetype events are
-- internal to :cached(). The cheapest CORRECT construction on public jecs
-- (Q9 conclusion): per-component signals (`world:added` / `world:removed`)
-- plus a membership set for the observer's terms, seeded with the entities
-- that already match; transitions fire enter/leave.
--
-- Constraints from M0 (Q5, how_to/110_hooks): hook callbacks run INSIDE
-- world operations — this module never makes structural changes itself; it
-- only calls user callbacks (which are documented not to).

local jecs = require("../../vendor/jecs/src/jecs")

local Observer = {}
Observer.__index = Observer

type Options = {
	onEnter: (e: any, ...any) -> (),
	onLeave: (e: any) -> (),
}

export type Observer = typeof(setmetatable({} :: {
	world: any,
	terms: { any },
	members: { [number]: boolean },
	options: Options,
	unsubs: { () -> () },
}, Observer))

local function matchesTerms(world: any, e: any, terms: { any }): boolean
	for _, t in terms do
		if not world:has(e, t) then
			return false
		end
	end
	return true
end

function Observer.new(world: any, terms: { any }, options: Options): Observer
	local self = setmetatable({}, Observer)
	self.world = world
	self.terms = terms
	self.members = {}
	self.options = options
	self.unsubs = {}

	-- Seed: entities that already match (their `onEnter` fires once, at
	-- creation — test T1 documents that as the contract).
	for _, e in world:query(table.unpack(terms)) do
		self.members[e] = true
		options.onEnter(e)
	end

	-- React to every term being added/removed. A transition happens only when
	-- membership actually flips (T2/T3/T4).
	for _, t in terms do
		table.insert(
			self.unsubs,
			world:added(t, function(e)
				if not self.members[e] and matchesTerms(world, e, terms) then
					self.members[e] = true
					options.onEnter(e)
				end
			end)
		)
		table.insert(
			self.unsubs,
			world:removed(t, function(e, _id, delete)
				if self.members[e] then
					self.members[e] = nil
					options.onLeave(e)
				end
				-- delete or not: the member is gone either way (T5)
				if delete then
					self.members[e] = nil
				end
			end)
		)
	end
	return self
end

function Observer:disconnect()
	for _, unsub in self.unsubs do
		unsub()
	end
	self.unsubs = {}
	self.members = {}
end

return Observer
