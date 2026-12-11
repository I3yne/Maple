--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/10-startup/input.mple.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new(); events:declare("Tick")
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	-- startup file lists (draft §6.2, D028): stems top-down, bootstrap order
	-- PreStartup -> Startup -> PostStartup -> Ready run once (SPEC §10)
	sched:declareStartup({ "PreStartup", "Startup", "PostStartup", "Ready" })

	sched:registerStartup("Ready", "maple/golden/10-startup/input.mple:16", function()
		events:post("Tick", { id = 99 })
	end)
	sched:connect()
	return { scheduler = sched, events = events }
end

return Gen
