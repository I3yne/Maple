--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/15-struct/input.mple.
-- `struct` is a compile-time template only (SPEC §2.3): the O-01 name check
-- and the D008 annotation check produce no runtime code — a passing file
-- emits exactly the entity creation the source asks for. MAPLE0503 (the
-- mismatch case) is described in CODEGEN_NOTES.md, not executed here.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Position = opts.Position
	local Velocity = opts.Velocity
	local Health = opts.Health
	local Hostile = opts.Hostile
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/15-struct/input.mple:20", function()
		local slime = world:entity()
		world:set(slime, Position, { x = 2, y = 1, z = 8 })
		world:set(slime, Velocity, { x = 1, y = 0, z = 0 })
		world:set(slime, Health, 200)
		world:add(slime, Hostile)
		local slime2 = world:entity()
		world:set(slime2, Position, { x = 0, y = 0, z = 0 })
		world:set(slime2, Velocity, { x = 0, y = 0, z = 0 })
		world:set(slime2, Health, 100)
		world:add(slime2, Hostile)
		world:set(slime, Health, 150)
		opts.result = { slime = slime, slime2 = slime2 }
	end)
	sched:connect()
	return { scheduler = sched, sink = opts } -- handler writes sink.result after the tick
end

return Gen
