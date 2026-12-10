-- Golden test 17-rewrites: value components decrement via set; the entity
-- that reaches 0 loses Health mid-loop (safe, Q12); table components mutate
-- in place.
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
local Health = world:component()
local Position = world:component()

local h1 = world:entity()
world:set(h1, Health, 1)
local h3 = world:entity()
world:set(h3, Health, 3)
local p1 = world:entity()
world:set(p1, Position, { x = 10, y = 0, z = 0 })
local p2 = world:entity()
world:set(p2, Position, { x = 20, y = 0, z = 0 })

local rs = Harness.fakeRunService()
Gen.build(world, rs, { Health = Health, Position = Position })
rs:fire("Heartbeat", 0.016)

check("17 decrement stored via set", world:get(h3, Health) == 2, tostring(world:get(h3, Health)))
check("17 zero removes Health in own loop", not world:has(h1, Health))
check("17 table mutated in place", world:get(p1, Position).x == 11 and world:get(p2, Position).x == 21,
	`{world:get(p1, Position).x},{world:get(p2, Position).x}`)

print(failures == 0 and "17 PASS" or `17 FAILURES: {failures}`)
if failures > 0 then
	error("17 failed", 0)
end
