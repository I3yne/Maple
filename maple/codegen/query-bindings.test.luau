--!strict
-- O-21 binding-rule foundation (D035, SPEC §4.4): pins the jecs facts the
-- rule depends on. If vendored jecs ever changes slot layout, pair-value
-- yields, world:target, or add-idempotence, this fails in the gate.
local jecs = require("../../vendor/jecs/src/jecs")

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
local Hostile = world:component() -- tag (added, no value)
local Enemy = world:component()
local Dead = world:component()
local Shield = world:component()
local ChildOf = world:component()
local DealsDamage = world:component() -- valued relation

local player = world:entity()
local slime = world:entity()
local e = world:entity()
world:set(e, Position, { x = 1 })
world:set(e, Velocity, { x = 2 })
world:add(e, Enemy)
world:add(e, Hostile)
world:add(e, jecs.pair(ChildOf, player))
world:set(e, jecs.pair(DealsDamage, slime), 25)

-- positional slots: value terms keep their positions around a nil pair slot
local gotA, gotB, gotC
for _, a, b, c in world:query(Velocity, jecs.pair(ChildOf, jecs.w), Position) do
	gotA, gotB, gotC = a, b, c
end
check("slots are positional (vel, nil, pos)",
	gotA ~= nil and gotB == nil and gotC ~= nil,
	`a={gotA} b={gotB} c={gotC}`)

-- tag term: slot exists but carries no value
local tagVal = "sentinel"
for _, v in world:query(Hostile) do
	tagVal = v
end
check("tag slot carries no value", tagVal == nil, `v={tagVal}`)

-- given-target non-valued pair: no value
local pairVal = "sentinel"
for _, v in world:query(jecs.pair(ChildOf, player)) do
	pairVal = v
end
check("given-target unvalued pair yields no value", pairVal == nil)

-- valued pairs yield their value, wildcard and given target alike
local wildcardVal: any
for _, v in world:query(jecs.pair(DealsDamage, jecs.w)) do
	wildcardVal = v
end
check("valued wildcard pair yields the value", wildcardVal == 25, tostring(wildcardVal))
local givenVal: any
for _, v in world:query(jecs.pair(DealsDamage, slime)) do
	givenVal = v
end
check("valued given-target pair yields the value", givenVal == 25, tostring(givenVal))

-- with/without are modifiers: no extra slot
local mods = 0
for _, pos in world:query(Position):with(Enemy):without(Dead) do
	mods += 1
	check("with/without term value present", pos ~= nil)
end
check("with/without still iterate", mods == 1)

-- world:target returns the pair's target (wildcard-variable source, SPEC §5)
check("world:target returns the target", world:target(e, ChildOf) == player)

-- optional terms are a separate get (D011): get on this entity is nil
check("optional get is nil when absent", world:get(e, Shield) == nil)

-- add is idempotent; repeated set re-fires changed (why tags use add, D035)
local added, changed = 0, 0
local T = world:component()
local te = world:entity()
world:added(T, function()
	added += 1
end)
world:changed(T, function()
	changed += 1
end)
world:add(te, T)
world:add(te, T)
check("add fires added once", added == 1 and changed == 0, `added={added} changed={changed}`)
world:set(te, T, true)
world:set(te, T, true)
check("repeated set re-fires changed", changed == 2, `changed={changed}`)

print(failures == 0 and "O21 BINDINGS PASS" or `O21 BINDINGS FAILURES: {failures}`)
if failures > 0 then
	error("o21 bindings failed", 0)
end
