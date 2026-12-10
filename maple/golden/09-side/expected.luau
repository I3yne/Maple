--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/09-side/input.mple (client).
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Tick")
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "client",
		onTickEnd = function(ev: string)
			if ev == "PreRender" then
				events:rotate("Tick")
			end
		end,
	})
	sched:declareEvent("PreRender", { "Render" })
	sched:register("Render", "maple/golden/09-side/input.mple:16", function()
		events:post("Tick", { id = 1 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
