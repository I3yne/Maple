-- Red-first test for maple/runtime/observer.luau (M4; Q9: jecs has no public
-- multi-term observer — enter/leave built on per-component hooks).
local jecs = require("../../../vendor/jecs/src/jecs")
local Observer = require("../../runtime/observer")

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
local Buff = world:component()

local enters, leaves = {}, {}
local obs = Observer.new(world, { Health, Buff }, {
	onEnter = function(e)
		table.insert(enters, e)
	end,
	onLeave = function(e)
		table.insert(leaves, e)
	end,
})

-- T1: entities that already match are seeded as entered
local seed = world:entity()
world:set(seed, Health, 10)
world:set(seed, Buff, true)
check("T1 pre-existing match fires enter at creation", #enters == 1 and enters[1] == seed, tostring(#enters))

-- T2: gaining the last missing component enters
local e2 = world:entity()
world:set(e2, Health, 5)
check("T2 not entered yet", #enters == 1, tostring(#enters))
world:set(e2, Buff, true)
check("T2 entering on last component", #enters == 2 and enters[2] == e2, tostring(#enters))

-- T3: losing either component leaves
world:remove(e2, Buff)
check("T3 leave on component removal", #leaves == 1 and leaves[1] == e2, tostring(#leaves))

-- T4: re-entering after re-adding
world:set(e2, Buff, true)
check("T4 re-enter", #enters == 3 and enters[3] == e2, tostring(#enters))

-- T5: deleting an entity leaves exactly once and stops further events
world:delete(e2)
check("T5 leave on delete", #leaves == 2 and leaves[2] == e2, tostring(#leaves))
world:set(seed, Health, 11) -- change must NOT fire enter/leave
check("T5 set on existing does not re-enter", #enters == 3, tostring(#enters))

-- T6: unsubscribe stops callbacks
local before = #enters
obs:disconnect()
world:set(seed, Buff, false)
world:set(seed, Buff, true)
check("T6 disconnected observer is silent", #enters == before and #leaves >= 2, `{#enters}/{before}`)

-- T7 (B3c, draft `observe … { A, !B }`): excluded terms gate membership —
-- an entity with the excluded component never enters, and gaining/losing it
-- leaves/enters.
local enters7, leaves7 = {}, {}
local Poisoned = world:component()
local Dead = world:component()
local obs7 = Observer.new(world, { Health }, {
	excluded = { Dead },
	onEnter = function(e)
		table.insert(enters7, e)
	end,
	onLeave = function(e)
		table.insert(leaves7, e)
	end,
})
local a, b = world:entity(), world:entity()
world:set(b, Dead, true) -- excluded BEFORE the positive terms arrive
world:set(a, Health, 3)
world:set(b, Health, 4)
check("T7 excluded entity never enters", #enters7 == 1 and enters7[1] == a, tostring(#enters7))
world:remove(b, Dead)
check("T7 enter after excluded term removed", #enters7 == 2 and enters7[2] == b, tostring(#enters7))
world:set(a, Dead, true)
check("T7 leave when excluded term added", #leaves7 == 1 and leaves7[1] == a, tostring(#leaves7))
obs7:disconnect()

print(failures == 0 and "ALL OBSERVER TESTS PASSED" or `OBSERVER FAILURES: {failures}`)
if failures > 0 then
	error("observer tests failed", 0)
end
