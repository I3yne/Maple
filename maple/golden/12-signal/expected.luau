--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/12-signal/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health, changes = opts.Health, opts.changes
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })

	world:changed(Health, function(e: any, id: any, value: any)
		table.insert(changes, { e = e, hp = value.hp })
	end)

	sched:register("Update", "maple/golden/12-signal/input.mple:16", function()
		for e, hp in world:query(Health) do
			world:set(e, Health, { hp = hp.hp + 1 })
		end
	end)
	sched:connect()
	return { scheduler = sched, changes = changes }
end

return Gen
-- `on change` -> world:changed (SPEC §7.1): multi-listener run evidence C25;
-- fires on `set` only, never on in-place mutation (Q5, D023); several hooks
-- per component allowed (O-14f); `set` rebuilds the struct (SPEC §2.6).
