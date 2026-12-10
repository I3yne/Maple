--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/19-observe/input.mple.
-- `observe enter/leave { ... }` with identical terms compiles to ONE runtime
-- observer (shared membership set — the emitter merges the pair); `!Dead`
-- maps to `excluded` (B3c runtime extension). Declared params are bound by
-- codegen: `hp` is fetched with world:get at callback time (Q11 reads), the
-- runtime only passes the entity. Observers register at module load (the
-- statements are top-level), before any handler runs.
local Scheduler = require("../../runtime/scheduler")
local Observer = require("../../runtime/observer")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local Poisoned = opts.Poisoned
	local Dead = opts.Dead
	local enters, leaves = opts.enters, opts.leaves
	-- observe enter/leave merged (same terms): one Observer, both callbacks
	local _obs = Observer.new(world, { Health, Poisoned }, {
		excluded = { Dead },
		onEnter = function(e: any)
			local hp = world:get(e, Health) -- bound declared param (e, hp)
			table.insert(enters, { e = e, hp = hp })
		end,
		onLeave = function(e: any)
			table.insert(leaves, e)
		end,
	})
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/19-observe/input.mple:18", function()
		for e, hp in world:query(Health) do
			hp = hp - 1
			world:set(e, Health, hp)
		end
	end)
	sched:connect()
	return { scheduler = sched, observer = _obs }
end

return Gen
