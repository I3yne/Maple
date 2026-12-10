--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/11-events/input.mple.
local Scheduler = require("../../runtime/scheduler")
local EventStore = require("../../runtime/events")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local events = EventStore.new()
	events:declare("Damage")
	-- reader cursor state lives at the `for ev in events` site (one per site);
	-- codegen initialises it when the module loads, before any post
	local siteCursor = events:reader("Damage", "maple/golden/11-events/input.mple:14")
	local consumed = opts.consumed -- { } the test observes what the loop saw
	local sched = Scheduler.new({
		runService = runService,
		side = opts.side or "server",
		onTickEnd = function(ev: string)
			if ev == "Heartbeat" then
				events:rotate("Damage") -- home schedule rotation (O-08)
			end
		end,
	})
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/11-events/input.mple:13", function()
		for ev in siteCursor:iter() do
			table.insert(consumed, ev.amount)
		end
	end)
	sched:connect()
	-- an emitter outside the loop (e.g. another system) posts Damage
	function Gen.emitDamage(amount: number)
		events:post("Damage", { amount = amount })
	end
	return { scheduler = sched, events = events, consumed = consumed }
end

return Gen
