--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/04-exclusions/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local Frozen = opts.Frozen
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/04-exclusions/input.mple:13", function()
		for e, hp in world:query(Health):without(Frozen) do
			world:set(e, Health, hp - 1)
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
