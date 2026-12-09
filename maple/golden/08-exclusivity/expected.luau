--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/08-exclusivity/input.mple.
local jecs = require("../../../vendor/jecs/src/jecs")
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	-- registry: relation Parent @exclusive -> jecs.Exclusive term
	local Parent = opts.Parent
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/08-exclusivity/input.mple:13", function()
		-- golden placeholder body
	end)
	sched:connect()
	return { scheduler = sched, Parent = Parent }
end

-- The exclusive semantics live in the emitted relation term itself.
function Gen.exclusiveTerm(): any
	return jecs.Exclusive
end

return Gen
