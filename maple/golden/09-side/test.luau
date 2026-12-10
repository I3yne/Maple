-- Golden test r9-side: the same generated shape builds on the client, and the
-- scheduler rejects the client-only event when built for the server (the
-- runtime half of the MAPLE0502 contract).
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
local bundle = Gen.build(world, rs, { side = "client" })
local reader = bundle.events:reader("Tick", "r9")
rs:fire("PreRender", 0.016)
local n = 0
for _ in reader:iter() do
	n += 1
end
check("r9 client PreRender runs", n == 1, tostring(n))

local okServer = pcall(function()
	Gen.build(world, Harness.fakeRunService(), { side = "server" })
end)
check("r9 server build of a client-only event errors", not okServer)

print(failures == 0 and "r9 PASS" or `r9 FAILURES: {failures}`)
if failures > 0 then
	error("r9 failed", 0)
end
