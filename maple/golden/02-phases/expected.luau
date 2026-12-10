--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/02-phases/input.mple.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new(); events:declare("Tick")
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server", onTickEnd = function(ev: string) if ev == "Heartbeat" or ev == "Stepped" then events:rotate("Tick") end end }); sched:declareEvent("Heartbeat", { "First", "Second" }); sched:declareEvent("Stepped", { "FirstStepped" })
	sched:register("First", "maple/golden/02-phases/input.mple:12", function()
		events:post("Tick", { id = 10 })
	end)

	sched:register("Second", "maple/golden/02-phases/input.mple:16", function()
		events:post("Tick", { id = 20 })
	end)

	sched:register("FirstStepped", "maple/golden/02-phases/input.mple:20", function()
		events:post("Tick", { id = 30 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
-- listed order = phase order for that event (O-05); the same phase name may
-- appear under only one event (MAPLE0506); each event carries only its phases.
