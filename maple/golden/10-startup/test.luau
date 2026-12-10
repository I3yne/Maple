-- Golden test r10-startup: runStartup runs phases in declared order, once;
-- a Ready handler emits into the event store.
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
local reader = bundle.events:reader("Tick", "r10")

bundle.scheduler:runStartup()
local n = 0
for _ in reader:iter() do
	n += 1
end
check("r10 startup ran the Ready handler once", n == 1, tostring(n))

bundle.scheduler:runStartup() -- second call is a no-op
n = 0
for _ in reader:iter() do
	n += 1
end
check("r10 startup is once-only", n == 0, tostring(n))

print(failures == 0 and "r10 PASS" or `r10 FAILURES: {failures}`)
if failures > 0 then
	error("r10 failed", 0)
end
