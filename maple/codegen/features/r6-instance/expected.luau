--!strict
-- GOLDEN OUTPUT (hand-written, M3) for features/r6-instance/input.mple.
local Scheduler = require("../../../runtime/scheduler")
local Binding = require("../../../runtime/binding")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Holder = opts.Holder
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "features/r6-instance/input.mple:15", function()
		for _e in world:query(Holder) do
			-- golden placeholder body
		end
	end)
	sched:connect()
	local binding = Binding.new(world, opts.collectionService, {})
	binding:bindTag("Y")
	return { scheduler = sched, binding = binding }
end

return Gen
