--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/01-schedule/input.mple.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new(); events:declare("Tick"); local sched = Scheduler.new({ runService = runService, side = opts.side or "server", onTickEnd = function(ev: string) if ev == "Heartbeat" then events:rotate("Tick") end end }); sched:declareEvent("Heartbeat", { "Update", "Late" })
	sched:register("Update", "maple/golden/01-schedule/input.mple:11", function()
		events:post("Tick", { id = 1 })
	end)

	sched:register("Late", "maple/golden/01-schedule/input.mple:15", function()
		events:post("Tick", { id = 2 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
-- home schedule = the first `schedule` statement: only its tick end rotates
-- buffers (O-08); one connection per event (Q15a); register orderKey pins the
-- handler's source line (D009, O-12).
