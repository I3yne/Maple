-- Golden test r7-fixed: one tick of N frames' time runs at most maxSteps
-- fixed steps; sub-threshold time accumulates.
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
local bundle = Gen.build(world, rs, { fixedStep = 0.1, maxSteps = 3 })
local reader = bundle.events:reader("Tick", "r7")

rs:fire("Heartbeat", 1.0) -- 10 frames' time -> capped at 3 steps
local n = 0
for _ in reader:iter() do
	n += 1
end
check("r7 catch-up capped", n == 3, tostring(n))

rs:fire("Heartbeat", 0.05) -- half a step: nothing yet
n = 0
for _ in reader:iter() do
	n += 1
end
check("r7 sub-step accumulates silently", n == 0, tostring(n))

rs:fire("Heartbeat", 0.05) -- completes the step
n = 0
for _ in reader:iter() do
	n += 1
end
check("r7 accumulator fires the step", n == 1, tostring(n))

print(failures == 0 and "r7 PASS" or `r7 FAILURES: {failures}`)
if failures > 0 then
	error("r7 failed", 0)
end
