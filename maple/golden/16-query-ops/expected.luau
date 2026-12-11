--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/16-query-ops/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Position, Velocity, Shield = opts.Position, opts.Velocity, opts.Shield
	local Enemy, Dead, counters = opts.Enemy, opts.Dead, opts.counters
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })


	sched:register("Update", "maple/golden/16-query-ops/input.mple:14", function()
		local moving = world:query(Position, Velocity):without(Dead):cached()
		for e, pos, vel in moving do
			pos.x += vel.x; counters.cached += 1
		end
		for e, pos in world:query(Position):with(Enemy) do
			local shield = world:get(e, Shield); counters.filter += 1
			if shield == nil then counters.optionalNil += 1 else counters.optionalSet += 1 end
		end
		for e, vel, pos in world:query(Velocity, Position):without(Dead) do
			counters.kwA += 1
		end
		for e, pos, vel in world:query(Position, Velocity):with(Enemy) do
			local shield2 = world:get(e, Shield); counters.kwB += 1
			if shield2 == nil then counters.kwNil += 1 else counters.kwSet += 1 end
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
-- Term kinds (O-14a): !T/without -> :without; &T/with/required -> :with or
-- positive; -T/read/const read-only is compile-time only; +T/?T optional =
-- separate world:get (Q4); `@cached query` -> :cached() (Q3), auto-invalidating.
