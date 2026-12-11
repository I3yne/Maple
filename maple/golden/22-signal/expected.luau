--!strict
-- GOLDEN OUTPUT (hand-written, M7) for maple/golden/22-signal/input.mple — signals (SPEC §7.4, D044): Mint's Signal runtime, build-local instances in the bundle.
local Scheduler = require("../../runtime/scheduler")
local Signal = require("../../runtime/Signal")
local Gen = {}
function Gen.build(world: any, runService: any, opts: any?)
opts = opts or {}; local Damage = Signal.new(); local sched = Scheduler.new({ runService = runService, side = opts.side or "server" }); sched:declareEvent("Heartbeat", { "Update" })
sched:register("Update", "maple/golden/22-signal/input.mple:8", function()
  Damage:Fire(7)
end)
sched:connect()
return { scheduler = sched, signals = { Damage = Damage } }
end

return Gen
