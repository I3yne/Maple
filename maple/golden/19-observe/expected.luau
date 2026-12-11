--!strict
-- GOLDEN OUTPUT (hand-written, B3b) for maple/golden/19-observe/input.mple.
local Scheduler = require("../../runtime/scheduler")
local Observer = require("../../runtime/observer")
local Gen = {}
function Gen.build(world: any, runService: any, opts: any?)
	opts = opts or {}; local Health, Poisoned, Dead = opts.Health, opts.Poisoned, opts.Dead; local enters, leaves = opts.enters, opts.leaves
	local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })

	local enterObs = Observer.new(world, { Health, Poisoned }, {
		excluded = { Dead },
		onEnter = function(e: any) local hp = world:get(e, Health); table.insert(enters, { e = e, hp = hp }) end,
		onLeave = function() end })
	local leaveObs = Observer.new(world, { Health, Poisoned }, {
		excluded = { Dead },
		onEnter = function() end,
		onLeave = function(e: any) table.insert(leaves, e) end })
	sched:register("Update", "maple/golden/19-observe/input.mple:18", function()
		for e, hp in world:query(Health) do
			hp = hp - 1; world:set(e, Health, hp)
		end
	end)
	sched:connect()
	return { scheduler = sched, observers = { enterObs, leaveObs } }
end

return Gen
-- Two observe statements -> two runtime observers (no merging in Round 0);
-- `!Dead` -> excluded (B3c extension); declared params (e, hp) are bound by
-- codegen via world:get (Q11 reads), the runtime passes only the entity.
