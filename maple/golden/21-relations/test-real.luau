-- M5 real-output adaptation of test.luau (require swap + test-owned
-- wildcard query): the source's wildcard loop body is a comment, so the
-- real output cannot fill `seen` (expected.luau's body is hand-written
-- instrumentation). The handler's pair creation is observed with the SAME
-- wildcard query the test runs itself after the tick: exactly one
-- DealsDamage pair exists, carrying25.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./21-relations")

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
local ChildOf = world:component()
local DealsDamage = world:component()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { ChildOf = ChildOf, DealsDamage = DealsDamage })
rs:fire("Heartbeat", 0.016)

-- recover the handler's entities via the wildcard query
local seen = {}
for _, dmg in world:query(jecs.pair(DealsDamage, jecs.w)) do
	table.insert(seen, dmg)
end
check("21 wildcard query saw the pair value", #seen == 1 and seen[1] == 25, tostring(seen[1]))

print(failures == 0 and "21 PASS" or `21 FAILURES: {failures}`)
if failures > 0 then
	error("21 failed", 0)
end
