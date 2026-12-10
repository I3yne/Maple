--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/21-relations/input.mple.
-- `relation R` -> a component id; `ChildOf(player)` in an entity body ->
-- world:add(sword, jecs.pair(ChildOf, player)); `DealsDamage(slime) = 25`
-- -> world:set(sword, jecs.pair(DealsDamage, slime), 25); the wildcard term
-- `DealsDamage(_)` -> jecs.pair(DealsDamage, jecs.w) in the query (Q6).
-- Cleanup on target deletion is jecs defaults (O-14d) — no attribute.
local jecs = require("../../../vendor/jecs/src/jecs")
local Scheduler = require("../../runtime/scheduler")

local Gen = {}

function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}
	local ChildOf = opts.ChildOf
	local DealsDamage = opts.DealsDamage
	local seen = opts.seen -- { } what the wildcard loop observed
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/21-relations/input.mple:9", function()
		local player = world:entity()
		local slime = world:entity()
		local sword = world:entity()
		world:add(sword, jecs.pair(ChildOf, player))
		world:set(sword, jecs.pair(DealsDamage, slime), 25)
		for e, dmg in world:query(jecs.pair(DealsDamage, jecs.w)) do
			table.insert(seen, dmg)
		end
	end)
	sched:connect()
	return { scheduler = sched, result = opts.result }
end

return Gen
