--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/06-instance/input.mple.
local Scheduler = require("../../runtime/scheduler")
local Binding = require("../../runtime/binding")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Holder = opts.Holder
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	-- @collection tag Y bootstrap: lookup-or-create per tagged Instance (O-07)
	local binding = Binding.new(world, opts.collectionService, {}); binding:bindTag("Y", opts.Y)
	sched:register("Update", "maple/golden/06-instance/input.mple:15", function()
		for e in world:query(Holder) do
			-- the bound Part is reachable via e.get(Part) / InstanceRef
		end
	end)
	sched:connect()
	return { scheduler = sched, binding = binding }
end

return Gen
