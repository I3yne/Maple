--!strict
-- GOLDEN OUTPUT (hand-written, M3) for features/r2-phases/input.mple.
local Scheduler = require("../../../runtime/scheduler")
local EventStore = require("../../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Tick")
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "server",
		onTickEnd = function(ev: string)
			if ev == "Heartbeat" or ev == "Stepped" then
				events:rotate("Tick")
			end
		end,
	})
	sched:declareEvent("Heartbeat", { "First", "Second" })
	sched:declareEvent("Stepped", { "FirstStepped" })
	sched:register("First", "features/r2-phases/input.mple:7", function()
		events:post("Tick", { id = 10 })
	end)
	sched:register("Second", "features/r2-phases/input.mple:11", function()
		events:post("Tick", { id = 20 })
	end)
	sched:register("FirstStepped", "features/r2-phases/input.mple:15", function()
		events:post("Tick", { id = 30 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
