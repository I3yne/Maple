--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/14-entity/input.mple.
-- Entity statements and method calls compile with NO world plumbing: the
-- default world fills every slot (O-02), including method calls on locals
-- (`bullet.set(...)`) — the hard case from inputs §5. `entity slime { }`
-- with no struct named Slime is unchecked at compile time (O-01); the
-- runtime is the same for every form.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Position = opts.Position
	local Hostile = opts.Hostile
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/14-entity/input.mple:10", function()
		local bullet = world:entity()
		world:set(bullet, Position, { x = 0, y = 2, z = 2 })
		local slime = world:entity()
		world:set(slime, Position, { x = 2, y = 1, z = 8 })
		world:add(slime, Hostile)
		world:set(bullet, Position, { x = 1, y = 2, z = 2 })
		world:add(bullet, Hostile)
		local p = world:get(bullet, Position)
		local hostile = world:has(bullet, Hostile)
		world:remove(bullet, Hostile)
		world:delete(bullet)
		world:delete(slime)
		opts.result = { p = p, hostile = hostile, bullet = bullet, slime = slime }
	end)
	sched:connect()
	return { scheduler = sched, sink = opts } -- handler writes sink.result after the tick
end

return Gen
