-- Lune host shims for SignalPlus (no `script`/`task` globals outside
-- Roblox; Mint's round15_real.rs getfenv pattern).
(getfenv(0) :: any).script = { GetAttribute = function() return false end }
if (getfenv(0) :: any).task == nil then
	(getfenv(0) :: any).task = require("@lune/task")
end

-- Golden test 22-signal: a `signal` declaration produces a live
-- SignalPlus signal (Mint's runtime, D044); the handler's Fire reaches a
-- test-side Connect, and a test-side Fire reaches the same listeners.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./expected")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

local world = jecs.world()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, {})

local got = {}
local conn = bundle.signals.Damage:Connect(function(amount: number)
	table.insert(got, amount)
end)

rs:fire("Heartbeat", 0.016)
check("handler Fire reached the connection", #got == 1 and got[1] == 7,
	tostring(got[1]))

bundle.signals.Damage:Fire(9)
check("test-side Fire reached the connection", #got == 2 and got[2] == 9,
	tostring(got[2]))

conn:Disconnect()
bundle.signals.Damage:Fire(11)
check("Disconnect stops delivery", #got == 2, tostring(#got))

print(failures == 0 and "22 PASS" or `22 FAILURES: {failures}`)
if failures > 0 then
	error("22 failed", 0)
end
