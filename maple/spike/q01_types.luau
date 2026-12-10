-- Q1: Is EntityId a plain number? What must a compiler know about its type?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local e = world:entity()
print("Q1 typeof entity:", typeof(e))
print("Q1 entity is number:", type(e) == "number")
print("Q1 entity value:", e)
-- generation/id split
local id = jecs.ECS_ID(e)
local gen = jecs.ECS_GENERATION(e)
print("Q1 ECS_ID, ECS_GENERATION:", id, gen)
-- pairs are numbers too
local Comp = world:component()
local p = jecs.pair(Comp, world:entity())
print("Q1 pair is number:", type(p) == "number", "ECS_IS_PAIR via > offset:", p > 2^26)
-- entity vs component typing at runtime: world:component() returns same kind of value
print("Q1 component is number:", type(Comp) == "number")
local ok, err = pcall(function() return e + 1 end)
print("Q1 arithmetic works (plain number):", ok, err)
