--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/07-fixed/input.mple.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Tick")
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "server",
		onTickEnd = function(ev: string)
			if ev == "Heartbeat" then
				events:rotate("Tick")
			end
		end,
	})
	sched:declareEvent("Heartbeat", { "Sim" })
	sched:register("Sim", "maple/golden/07-fixed/input.mple:10", function()
		events:post("Tick", { id = 1 })
	end)
	sched:setFixed("Sim", opts.fixedStep or 1 / 60, opts.maxSteps or 4)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
