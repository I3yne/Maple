--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/21-relations/input.mple.
local jecs = require("../../../vendor/jecs/src/jecs")
local Scheduler = require("../../runtime/scheduler")
local Gen = {}
function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}; local ChildOf, DealsDamage, seen = opts.ChildOf, opts.DealsDamage, opts.seen
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })
	sched:register("Update", "maple/golden/21-relations/input.mple:9", function()
		local player = world:entity()
		local slime = world:entity()
		local sword = world:entity(); world:add(sword, jecs.pair(ChildOf, player)); world:set(sword, jecs.pair(DealsDamage, slime), 25)
		for e, dmg in world:query(jecs.pair(DealsDamage, jecs.w)) do
			table.insert(seen, dmg)
		end
	end)
	sched:connect()
	return { scheduler = sched }
end

return Gen
-- `ChildOf(player)` -> jecs.pair(ChildOf, player) (Q6); `Rel(target) = v`
-- -> world:set on the pair; `DealsDamage(_)` -> jecs.pair(Rel, jecs.w) in
-- the query; cleanup on target deletion is jecs defaults (O-14d).
