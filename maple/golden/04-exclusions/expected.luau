--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/04-exclusions/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health, Frozen = opts.Health, opts.Frozen
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/04-exclusions/input.mple:11", function()
		for e, hp in world:query(Health):without(Frozen) do
			hp = hp - 1
			world:set(e, Health, hp)
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
-- `!Frozen` -> query:without(Frozen): excluded entities are never visited.
