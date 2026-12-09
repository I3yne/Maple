--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/05-collection/input.mple.
local Scheduler = require("../../runtime/scheduler")
local Binding = require("../../runtime/binding")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Carried = opts.Carried
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/05-collection/input.mple:15", function()
		for _e in world:query(Carried) do
			-- body placeholder (golden only)
		end
	end)
	sched:connect()
	-- @collection tag X bootstrap: lookup-or-create per tagged Instance
	local binding = Binding.new(world, opts.collectionService, {})
	binding:bindTag("X")
	return { scheduler = sched, binding = binding }
end

return Gen
