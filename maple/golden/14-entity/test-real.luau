-- M5 real-output adaptation of test.luau (require swap + capture
-- listeners): the source body's locals (`p`, `hostile`, `bullet`,
-- `slime`) are not exported by the real output (expected.luau's
-- `opts.result`/`sink` is hand-written instrumentation). The same facts
-- are captured with test-owned listeners registered before the build:
-- creation order and last Position value per entity (added + changed),
-- Hostile added, and absence after the handler despawns them.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./14-entity")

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
local Position = world:component()
local Hostile = world:component()

local pvals: { [number]: any } = {}
local hostiles: { [number]: boolean } = {}
local created: { number } = {}
world:added(Position, function(e, _id, v)
	pvals[e] = v
	table.insert(created, e)
end)
world:changed(Position, function(e, _id, v)
	pvals[e] = v
end)
world:added(Hostile, function(e)
	hostiles[e] = true
end)

local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Position = Position, Hostile = Hostile })
rs:fire("Heartbeat", 0.016)

-- creation order: bullet first, slime second (input lines 11 and 14)
local bullet, slime = created[1], created[2]
check("14 two entities created", #created == 2, tostring(#created))
check("14 get saw the set value", bullet ~= nil and pvals[bullet] ~= nil and pvals[bullet].x == 1 and pvals[bullet].y == 2,
	tostring(bullet ~= nil and pvals[bullet] and pvals[bullet].x))
check("14 has saw the added tag before remove", bullet ~= nil and hostiles[bullet] == true,
	tostring(bullet ~= nil and hostiles[bullet]))
check("14 despawned bullet", bullet ~= nil and not world:contains(bullet))
check("14 despawned slime", slime ~= nil and not world:contains(slime))

print(failures == 0 and "14 PASS" or `14 FAILURES: {failures}`)
if failures > 0 then
	error("14 failed", 0)
end
