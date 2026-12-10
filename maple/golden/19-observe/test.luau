-- Golden test 19-observe: enter fires once per first full match (with the
-- bound component value), never for excluded entities; leave fires when a
-- term stops matching; deleting a member leaves exactly once (T5 contract).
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
local Poisoned = world:component()
local Dead = world:component()
local enters, leaves = {}, {}
local rs = Harness.fakeRunService()
Gen.build(world, rs, { Health = Health, Poisoned = Poisoned, Dead = Dead, enters = enters, leaves = leaves })

local x = world:entity()
world:set(x, Dead, true) -- excluded before the positives arrive
world:set(x, Health, 7)
world:set(x, Poisoned, true)
check("19 excluded entity does not enter", #enters == 0, tostring(#enters))

world:remove(x, Dead)
check("19 enter after excluded term removed", #enters == 1 and enters[1].e == x and enters[1].hp == 7,
	`{#enters},{enters[1] and enters[1].hp}`)

world:remove(x, Poisoned)
check("19 leave when a term stops matching", #leaves == 1 and leaves[1] == x, tostring(#leaves))

world:set(x, Poisoned, true)
check("19 re-enter on re-match", #enters == 2, tostring(#enters))
world:delete(x)
check("19 leave exactly once on delete", #leaves == 2 and leaves[1] == x, tostring(#leaves))
check("19 no enter on delete", #enters == 2, tostring(#enters))

print(failures == 0 and "19 PASS" or `19 FAILURES: {failures}`)
if failures > 0 then
	error("19 failed", 0)
end
