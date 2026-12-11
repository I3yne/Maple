-- Golden test r8-exclusivity: the emitted Parent term IS jecs.Exclusive and
-- pairing a second child removes the first pair (Q6 run semantics).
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

check("r8 relation term maps to jecs.Exclusive", Gen.exclusiveTerm() == jecs.Exclusive)

local world = jecs.world()
local Parent = world:component()
world:add(Parent, jecs.Exclusive) -- relation marked exclusive (Q6)
-- exclusive = ONE TARGET PER HOLDER (Q6): the same holder re-paired to a
-- second target loses the first pair.
local e, targetA, targetB = world:entity(), world:entity(), world:entity()
world:set(e, jecs.pair(Parent, targetA), true)
world:set(e, jecs.pair(Parent, targetB), true)
check("r8 second pairing replaces the first",
	world:has(e, jecs.pair(Parent, targetA)) == false and world:has(e, jecs.pair(Parent, targetB)) == true,
	tostring(world:has(e, jecs.pair(Parent, targetA))) .. "/" .. tostring(world:has(e, jecs.pair(Parent, targetB))))

print(failures == 0 and "r8 PASS" or `r8 FAILURES: {failures}`)
if failures > 0 then
	error("r8 failed", 0)
end
