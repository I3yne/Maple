--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/16-query-ops/input.mple.
-- Term kinds (O-14a): `!T` -> :without(T); `&T` / required -> :with(T) or a
-- plain positive term; `-T` (read-only) and `+T` (optional) have NO jecs
-- equivalent (Q4) — read-only is compile-time only, optional compiles to a
-- separate world:get (may be nil). `@cached` -> :cached() (Q3), which keeps
-- auto-invalidation and must have a positive/with term (it does).
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Position = opts.Position
	local Velocity = opts.Velocity
	local Shield = opts.Shield
	local Enemy = opts.Enemy
	local Dead = opts.Dead
	local counters = opts.counters -- { cached, filter, optionalNil, optionalSet }
	-- `local moving = @cached query { ... }` — the query is a value (Q3)
	local moving = world:query(Position, Velocity):without(Dead):cached()
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/16-query-ops/input.mple:14", function()
		for e, pos, vel in moving do
			pos.x += vel.x -- in-place table mutation, verbatim (Q2)
			counters.cached += 1
		end
		for e, pos in world:query(Position):with(Enemy) do
			local shield = world:get(e, Shield) -- optional term = separate read (Q4)
			counters.filter += 1
			if shield == nil then
				counters.optionalNil += 1
			else
				counters.optionalSet += 1
			end
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
