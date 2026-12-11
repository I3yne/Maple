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

local Observer = {}
Observer.__index = Observer

type Options = {
	onEnter: (e: any, ...any) -> (),
	onLeave: (e: any) -> (),
	-- Terms the entity must NOT have (draft `observe … { A, !B }`, O-14a).
	-- Empty/absent = positive terms only (original behaviour).
	excluded: { any }?,
}

export type Observer = typeof(setmetatable({} :: {
	world: any,
	terms: { any },
	excluded: { any },
	members: { [number]: boolean },
	options: Options,
	unsubs: { () -> () },
}, Observer))

-- `ignore` (B3c run fact): inside a `removed` callback `world:has` still
-- returns true for the component being removed (probe: "inside removed:
-- has = true"), so a re-match triggered by an excluded term's removal must
-- skip that term. `added` callbacks see the component already (has = true).
local function matchesTerms(world: any, e: any, terms: { any }, excluded: { any }, ignore: any?): boolean
	for _, t in terms do
		if not world:has(e, t) then
			return false
		end
	end
	for _, t in excluded do
		if t ~= ignore and world:has(e, t) then
			return false
		end
	end
	return true
end

function Observer.new(world: any, terms: { any }, options: Options): Observer
	-- Literal init with an explicit cast (M3 typecheck fix): assigning
	-- fields onto `setmetatable({}, Observer)` one by one types them as
	-- `nil`/`{}` under the new solver and every later use fails.
	local self: Observer = setmetatable(
		{
			world = world,
			terms = terms,
			excluded = options.excluded or {},
			members = {},
			options = options,
			unsubs = {},
		} :: {
			world: any,
			terms: { any },
			excluded: { any },
			members: { [number]: boolean },
			options: Options,
			unsubs: { () -> () },
		},
		Observer
	)

	-- Seed: entities that already match (their `onEnter` fires once, at
	-- creation — test T1 documents that as the contract).
	for _, e in world:query(table.unpack(terms)) do
		if matchesTerms(world, e, terms, self.excluded) then
			self.members[e] = true
			options.onEnter(e)
		end
	end

	-- React to every term being added/removed. A transition happens only when
	-- membership actually flips (T2/T3/T4).
	-- Hoisted locals (M3 typecheck fix): the new solver rejects
	-- `table.insert(list, <call>)` — overload resolution treats the
	-- nested call as a one-argument form.
	for _, t in terms do
		local addedSub = world:added(t, function(e)
			if not self.members[e] and matchesTerms(world, e, terms, self.excluded) then
				self.members[e] = true
				options.onEnter(e)
			end
		end)
		table.insert(self.unsubs, addedSub)
		local removedSub = world:removed(t, function(e, _id, delete)
			if self.members[e] then
				self.members[e] = nil
				options.onLeave(e)
			end
			-- delete or not: the member is gone either way (T5)
			if delete then
				self.members[e] = nil
			end
		end)
		table.insert(self.unsubs, removedSub)
	end
	for _, t in self.excluded do
		local addedSub = world:added(t, function(e)
			if self.members[e] then
				self.members[e] = nil
				options.onLeave(e)
			end
		end)
		table.insert(self.unsubs, addedSub)
		local removedSub = world:removed(t, function(e, _id, delete)
			if delete then
				return -- dying entity: never enter
			end
			-- ignore `t` itself: its removal is what fired this callback
			-- and `world:has(e, t)` still reads true here (B3c probe)
			if not self.members[e] and matchesTerms(world, e, terms, self.excluded, t) then
				self.members[e] = true
				options.onEnter(e)
			end
		end)
		table.insert(self.unsubs, removedSub)
	end
	return self
end

function Observer.disconnect(self: Observer)
	for _, unsub in self.unsubs do
		unsub()
	end
	self.unsubs = {}
	self.members = {}
end

return Observer
