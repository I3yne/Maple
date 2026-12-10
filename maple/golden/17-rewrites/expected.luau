--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/17-rewrites/input.mple.
-- O-03: `hp -= 1` on a value component compiles to an assignment to the
-- local PLUS an explicit world:set — the local keeps the new value for the
-- later `hp <= 0` read (the rewrite must not desync them). Table mutation
-- (`pos.x += 1`) stays in place (Q2). Removing the CURRENT entity's
-- component inside its own loop is safe (Q12) and needs no buffer.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Health = opts.Health
	local Position = opts.Position
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/17-rewrites/input.mple:11", function()
		for e, hp in world:query(Health) do
			hp = hp - 1
			world:set(e, Health, hp)
			if hp <= 0 then
				world:remove(e, Health)
			end
		end
		for e, pos in world:query(Position) do
			pos.x += 1
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
