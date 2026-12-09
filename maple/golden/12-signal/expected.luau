--!strict
-- GOLDEN OUTPUT (hand-written, M3) for maple/golden/12-signal/input.mple.
-- The `on change Health` hook maps to world:set(Health, jecs.OnChange, fn)
-- (SPEC §9.1 / Q5): exactly one hook per component; in-place mutation of a
-- stored table does NOT fire OnChange (Q9 run).
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local changes = opts.changes -- { } the hook appends what it saw
	-- emitted hook (one per component per event — a second would be MAPLE05xx).
	-- RUN EVIDENCE (Q9 / _dbg_onchange): raw world:set(Comp, jecs.OnChange, fn)
	-- only wires when registered before the component record exists; the public
	-- world:changed(Comp, fn) wires late listeners too and is multi-listener.
	world:changed(Health, function(e: any, id: any, value: any)
		table.insert(changes, { e = e, hp = value.hp })
	end)
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/12-signal/input.mple:12", function()
		for e, hp in world:query(Health) do
			world:set(e, Health, { hp = hp.hp + 1 }) -- struct field update (SPEC §2)
		end
	end)
	sched:connect()
	return { scheduler = sched, changes = changes }
end

return Gen
