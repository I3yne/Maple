--!strict
-- R1-M0 O-21 probe: which query terms does jecs iteration actually yield a
-- value for? (vendored jecs 1.0.15, run under Lune; ROUND0_INPUTS O-21.)
-- The proposed rule: after `e`, one variable per required value component,
-- read-only value component, optional term (D011: separate get, so NOT
-- yielded by the query) and wildcard pair target; with/without, tags and
-- pairs with a given target produce none. This probe checks each claim.
local jecs = require("../../vendor/jecs/src/jecs")

local world = jecs.world()
local Position = world:component()
local Velocity = world:component()
local Hostile = world:component() -- used as a tag (never set with a value)
local Enemy = world:component() -- with/and term
local Dead = world:component() -- without term
local Shield = world:component() -- optional term
local ChildOf = world:component() -- relation (jecs built-in semantics? plain component here)
local DealsDamage = world:component() -- valued relation

local player = world:entity()
local slime = world:entity()

local e = world:entity()
world:set(e, Position, { x = 1, y = 2, z = 3 })
world:set(e, Velocity, { x = 4, y = 5, z = 6 })
world:add(e, Enemy)
world:add(e, Hostile) -- tag: added, no value
world:add(e, jecs.pair(ChildOf, player)) -- pair, no value on the pair
world:set(e, jecs.pair(DealsDamage, slime), 25) -- valued pair
-- no Dead, no Shield

print("== C1 required values: query(Position, Velocity) ==")
for ent, pos, vel in world:query(Position, Velocity) do
	print(`C1 ent={ent} pos={pos} vel={vel}`)
end

print("== C4 without: query(Position):without(Dead) ==")
for ent, pos in world:query(Position):without(Dead) do
	print(`C4 ent={ent} pos={pos}`)
end

print("== C5 with: query(Position):with(Enemy) ==")
for ent, pos in world:query(Position):with(Enemy) do
	print(`C5 ent={ent} pos={pos}`)
end

print("== C6 tag term: query(Hostile) — how many values? ==")
for ent, a, b, c in world:query(Hostile) do
	print(`C6 ent={ent} a={a} b={b} c={c}`)
end

print("== C7 given-target pair: query(pair(ChildOf, player)) ==")
for ent, a, b, c in world:query(jecs.pair(ChildOf, player)) do
	print(`C7 ent={ent} a={a} b={b} c={c}`)
end

print("== C8 wildcard pair (no value): query(pair(ChildOf, w)) ==")
for ent, a, b, c in world:query(jecs.pair(ChildOf, jecs.w)) do
	print(`C8 ent={ent} a={a} b={b} c={c}`)
end

print("== C9 wildcard pair (valued): query(pair(DealsDamage, w)) ==")
for ent, a, b, c in world:query(jecs.pair(DealsDamage, jecs.w)) do
	print(`C9 ent={ent} a={a} b={b} c={c}`)
end

print("== C10 mixed order: query(Velocity, pair(ChildOf,w), Position) ==")
for ent, a, b, c in world:query(Velocity, jecs.pair(ChildOf, jecs.w), Position) do
	print(`C10 ent={ent} a={a} b={b} c={c}`)
end

print("== C11 optional is a separate get (D011): query(Position) then get ==")
for ent, pos in world:query(Position) do
	print(`C11 ent={ent} pos={pos} shield={world:get(ent, Shield)}`)
end

print("== C12 tag+value mix: query(Hostile, Position) ==")
for ent, a, b in world:query(Hostile, Position) do
	print(`C12 ent={ent} a={a} b={b}`)
end

print("PROBE DONE")

print("== C13 given-target VALUED pair: query(pair(DealsDamage, slime)) ==")
for ent, a, b in world:query(jecs.pair(DealsDamage, slime)) do
	print(`C13 ent={ent} a={a} b={b}`)
end

print("== C14 target accessor (if any): world:target(e, ChildOf) ==")
local ok, res = pcall(function()
	return (world :: any):target(e, ChildOf)
end)
print(`C14 ok={ok} res={res}`)
local ok2, res2 = pcall(function()
	return (world :: any):target(e, jecs.pair(ChildOf, player))
end)
print(`C14b ok={ok2} res={res2}`)
print("PROBE DONE 2")
