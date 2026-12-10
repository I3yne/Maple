--!strict
-- GOLDEN OUTPUT (hand-written, M3): the shape maple codegen must emit for
-- maple/golden/01-schedule/input.mple. Round 0 does not run the compiler; this
-- file is the contract the Round 1 emitter must match (CODEGEN_NOTES.md).
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Tick")
	-- one connection per event (Mint scheduler shape); home schedule = the
	-- first `schedule` statement -> rotate buffers at its tick end (SPEC §10)
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "server",
		onTickEnd = function(ev: string)
			if ev == "Heartbeat" then
				events:rotate("Tick")
			end
		end,
	})
	sched:declareEvent("Heartbeat", { "Update", "Late" })
	-- registry order inside a phase: (file path, line)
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
