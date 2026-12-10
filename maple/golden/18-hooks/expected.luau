--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/18-hooks/input.mple.
-- Component hooks -> world:added / world:removed (C25 multi-listener, so a
-- second hook for the same component is legal per O-14f). Lifecycle hooks
-- have no jecs signal (D022 scope): the emitter keeps module-local listener
-- tables — construct fires after the compiled `entity { ... }` body is
-- composed, destroy fires immediately before the explicit despawn. Round 1
-- may lift these tables into a runtime/lifecycle module; the observable
-- contract (order and scope) is what this golden pins.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local Hostile = opts.Hostile
	local adds, removes = opts.adds, opts.removes
	local constructs, destroys = opts.constructs, opts.destroys
	-- `on add Health(e, hp)` / `on remove Health(e)` (one listener each)
	world:added(Health, function(e: any, _id: any, value: any)
		table.insert(adds, { e = e, hp = value })
	end)
	world:removed(Health, function(e: any)
		table.insert(removes, e)
	end)
	-- `on construct Entity(e)` / `on destroy Entity(e)` listener tables
	local constructListeners: { (any) -> () } = {}
	local destroyListeners: { (any) -> () } = {}
	table.insert(constructListeners, function(e: any)
		table.insert(constructs, e)
	end)
	table.insert(destroyListeners, function(e: any)
		table.insert(destroys, e)
	end)
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/18-hooks/input.mple:24", function()
		local goblin = world:entity()
		world:set(goblin, Health, 100)
		world:add(goblin, Hostile)
		for _, fn in constructListeners do
			fn(goblin)
		end
		for _, fn in destroyListeners do
			fn(goblin)
		end
		world:delete(goblin)  -- e.despawn() rewrites to world:delete (Q7)
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
