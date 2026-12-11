-- M5 real-output adaptation of test.luau (require swap + membership
-- observation): the source's observe bodies are comments, so the real
-- output's onEnter/onLeave are (correctly) empty and cannot fill
-- `enters`/`leaves`. The same T5 contract is observed through the
-- exposed `bundle.observers` membership sets (public `members` field of
-- runtime/observer.luau): enter adds the entity, leaving terms removes it,
-- delete clears it without re-entering. The bound `hp` read (Q11) is
-- checked from the world directly. "leave exactly once" degrades to
-- "leave on delete" — fire counts are unobservable through empty bodies
-- (GOLDEN_DIFF).
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./19-observe")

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
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, { Health = Health, Poisoned = Poisoned, Dead = Dead })
local enterObs, leaveObs = bundle.observers[1], bundle.observers[2]

local x = world:entity()
world:set(x, Dead, true) -- excluded before the positives arrive
world:set(x, Health, 7)
world:set(x, Poisoned, true)
check("19 excluded entity does not enter", enterObs.members[x] ~= true, tostring(enterObs.members[x]))

world:remove(x, Dead)
check("19 enter after excluded term removed",
	enterObs.members[x] == true and leaveObs.members[x] == true and world:get(x, Health) == 7,
	tostring(world:get(x, Health)))

world:remove(x, Poisoned)
check("19 leave when a term stops matching",
	enterObs.members[x] ~= true and leaveObs.members[x] ~= true,
	`{tostring(enterObs.members[x])},{tostring(leaveObs.members[x])}`)

world:set(x, Poisoned, true)
check("19 re-enter on re-match", enterObs.members[x] == true, tostring(enterObs.members[x]))
world:delete(x)
check("19 leave on delete", enterObs.members[x] ~= true and leaveObs.members[x] ~= true,
	`{tostring(enterObs.members[x])},{tostring(leaveObs.members[x])}`)
check("19 no enter on delete", enterObs.members[x] ~= true, tostring(enterObs.members[x]))

print(failures == 0 and "19 PASS" or `19 FAILURES: {failures}`)
if failures > 0 then
	error("19 failed", 0)
end
