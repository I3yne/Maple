-- Q4: query modifiers: with, without, optional terms, read-only?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Position = world:component()
local Velocity = world:component()
local Buff = world:component()
local Frozen = world:component()

local e1 = world:entity()
world:set(e1, Position, { x = 1 })
world:set(e1, Velocity, { x = 1 })
world:add(e1, Buff)
local e2 = world:entity()
world:set(e2, Position, { x = 2 })
world:set(e2, Velocity, { x = 2 })
world:add(e2, Frozen)

local q = world:query(Position):with(Buff):without(Frozen)
local n = 0
for _ in q do
	n += 1
end
print("Q4 with/without filter result (expect 1):", n)

print("Q4 has :optional method:", world:query(Position).optional ~= nil)
print("Q4 has :readonly/.read method:",
	world:query(Position).readonly ~= nil, world:query(Position).read ~= nil)
print("Q4 Query type methods present: with,without,cached,has,sort,archetypes,ids:",
	world:query(Position).with ~= nil,
	world:query(Position).without ~= nil,
	world:query(Position).cached ~= nil,
	world:query(Position).has ~= nil,
	world:query(Position).sort ~= nil,
	world:query(Position).archetypes ~= nil,
	world:query(Position).ids ~= nil
)
