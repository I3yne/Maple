--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/20-q15-schedule/input.mple.
-- One `schedule` block per usable RunService event (O-08/Q15, the eight of
-- Q15c); one connection per event (Mint scheduler shape, Q15a). The home
-- schedule is the FIRST statement (Heartbeat): only its tick end rotates
-- buffers (O-08) — non-home posts stay unread until the next home tick,
-- which the test pins. Rollback declares like any other event; the
-- MAPLE0515 warning is compiler-side only.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Tick")
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "client", -- PreRender/RenderStepped are client-side
		onTickEnd = function(ev: string)
			if ev == "Heartbeat" then -- home schedule = first `schedule` stmt
				events:rotate("Tick")
			end
		end,
	})
	sched:declareEvent("Heartbeat", { "Hb" })
	sched:declareEvent("PostSimulation", { "PostSim" })
	sched:declareEvent("PreAnimation", { "PreAnim" })
	sched:declareEvent("PreSimulation", { "PreSim" })
	sched:declareEvent("Stepped", { "Step" })
	sched:declareEvent("PreRender", { "PreRenderPhase" })
	sched:declareEvent("RenderStepped", { "RenderPhase" })
	sched:declareEvent("Rollback", { "RollbackPhase" })
	sched:register("Hb", "maple/golden/20-q15-schedule/input.mple:22", function()
		events:post("Tick", { id = 1 })
	end)
	sched:register("PostSim", "maple/golden/20-q15-schedule/input.mple:26", function()
		events:post("Tick", { id = 2 })
	end)
	sched:register("PreAnim", "maple/golden/20-q15-schedule/input.mple:30", function()
		events:post("Tick", { id = 3 })
	end)
	sched:register("PreSim", "maple/golden/20-q15-schedule/input.mple:34", function()
		events:post("Tick", { id = 4 })
	end)
	sched:register("Step", "maple/golden/20-q15-schedule/input.mple:38", function()
		events:post("Tick", { id = 5 })
	end)
	sched:register("PreRenderPhase", "maple/golden/20-q15-schedule/input.mple:42", function()
		events:post("Tick", { id = 6 })
	end)
	sched:register("RenderPhase", "maple/golden/20-q15-schedule/input.mple:46", function()
		events:post("Tick", { id = 7 })
	end)
	sched:register("RollbackPhase", "maple/golden/20-q15-schedule/input.mple:50", function()
		events:post("Tick", { id = 8 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
