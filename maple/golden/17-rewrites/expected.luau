--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/17-rewrites/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}; local Health, Position = opts.Health, opts.Position
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })

	sched:register("Update", "maple/golden/17-rewrites/input.mple:11", function()
		for e, hp in world:query(Health) do
			hp = hp - 1; world:set(e, Health, hp)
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
-- O-03: `hp -= 1` -> local assignment + world:set on the same source line;
-- removing the CURRENT entity's component inside its own loop is safe (Q12);
-- table mutation stays in place (Q2).
