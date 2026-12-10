-- Golden test 16-query-ops: the cached query skips `!Dead` entities; the
-- filter query visits only `&Enemy` entities; `+Shield` reads are nil or
-- the stored value per entity; in-place mutation moved pos.x by vel.x.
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
local Position = world:component()
local Velocity = world:component()
local Shield = world:component()
local Enemy = world:component()
local Dead = world:component()

local a = world:entity() -- cached + filter + shielded
world:set(a, Position, { x = 0, y = 0, z = 0 })
world:set(a, Velocity, { x = 5, y = 0, z = 0 })
world:set(a, Enemy, true)
world:set(a, Shield, 10)
local b = world:entity() -- cached but Dead -> excluded
world:set(b, Position, { x = 1, y = 0, z = 0 })
world:set(b, Velocity, { x = 1, y = 0, z = 0 })
world:set(b, Dead, true)
local c = world:entity() -- filter only, no Shield, no Velocity
world:set(c, Position, { x = 2, y = 0, z = 0 })
world:set(c, Enemy, true)
local d = world:entity() -- cached only, no Enemy
world:set(d, Position, { x = 3, y = 0, z = 0 })
world:set(d, Velocity, { x = 2, y = 0, z = 0 })

local counters = { cached = 0, filter = 0, optionalNil = 0, optionalSet = 0 }
local rs = Harness.fakeRunService()
Gen.build(world, rs, {
	Position = Position, Velocity = Velocity, Shield = Shield, Enemy = Enemy, Dead = Dead,
	counters = counters,
})
rs:fire("Heartbeat", 0.016)

check("16 cached loop visits a and d only", counters.cached == 2, tostring(counters.cached))
check("16 filter loop visits a and c only", counters.filter == 2, tostring(counters.filter))
check("16 optional present once", counters.optionalSet == 1, tostring(counters.optionalSet))
check("16 optional nil once", counters.optionalNil == 1, tostring(counters.optionalNil))
check("16 in-place mutation applied", world:get(a, Position).x == 5, tostring(world:get(a, Position).x))
check("16 excluded entity untouched", world:get(b, Position).x == 1, tostring(world:get(b, Position).x))

print(failures == 0 and "16 PASS" or `16 FAILURES: {failures}`)
if failures > 0 then
	error("16 failed", 0)
end
