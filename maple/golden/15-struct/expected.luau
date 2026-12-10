--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/15-struct/input.mple.
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local Position, Velocity = opts.Position, opts.Velocity
	local Health, Hostile = opts.Health, opts.Hostile
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	-- `struct Slime { ... }` is compile-time only: the emitter emits nothing
	-- for it (the template just authorises the entity statements below).
	-- Name-only matching (O-01) ignores the first letter: slime <-> Slime.
	-- An explicit `local slime2: Slime = ...` checks against the same struct
	-- (D008). Extra known components are allowed; MAPLE0503 on mismatch.
	-- The two entity statements below are the runtime the checks authorise;
	-- structs emit no code of their own (SPEC §2.3, plan M3 feature 3).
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
	return { scheduler = sched, sink = opts }
end

return Gen
