--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/18-hooks/input.mple.
local Scheduler = require("../../runtime/scheduler")
local Gen = {}
function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}; local Health, Hostile = opts.Health, opts.Hostile
	local adds, removes = opts.adds, opts.removes
	local constructs, destroys = opts.constructs, opts.destroys
	local constructListeners, destroyListeners = {}, {}
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })
	world:added(Health, function(e: any, _id: any, value: any)
		table.insert(adds, { e = e, hp = value })
	end)

	world:removed(Health, function(e: any)
		table.insert(removes, e)
	end)
	table.insert(constructListeners, function(e: any)
		table.insert(constructs, e)
	end)
	table.insert(destroyListeners, function(e: any)
		table.insert(destroys, e)
	end)
	sched:register("Update", "maple/golden/18-hooks/input.mple:24", function()
		local goblin = world:entity(); world:set(goblin, Health, 100); world:add(goblin, Hostile); for _, fn in constructListeners do fn(goblin) end
		for _, fn in destroyListeners do fn(goblin) end; world:delete(goblin)
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
-- Component hooks -> world:added / world:removed (C25, O-14f). Lifecycle
-- hooks have no jecs signal (D022 scope): module-local listener tables —
-- construct fires after the compiled `entity { ... }` body is composed,
-- destroy immediately before the explicit despawn (`e.despawn()` ->
-- world:delete, Q7). Round 1 may lift the tables to runtime/lifecycle.
