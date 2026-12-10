--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/03-queries/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/03-queries/input.mple:11", function()
		for e, hp in world:query(Health) do
			hp = hp - 1
			world:set(e, Health, hp)
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
-- `hp -= 1` rewrites to an assignment plus world:set (O-03); the local keeps
-- the new value for later reads; Q12: value updates don't move archetypes.
