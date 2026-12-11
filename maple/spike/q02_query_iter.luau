-- Q2: does the query iterator return the STORED table (so pos.x += ... mutates)
-- or a copy?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Position = world:component()
local e = world:entity()
world:set(e, Position, { x = 1, y = 2 })

local seen
for _, pos in world:query(Position) do
	seen = pos
	pos.x += 10 -- mutate the loop variable's table in place
end
print("Q2 loop value is stored reference:", rawequal(seen, world:get(e, Position)))
print("Q2 after in-loop mutation x =", world:get(e, Position).x)

-- scalar component: loop variable is the value itself; mutating a local copy
-- does NOT write back (a compiler must rewrite such writes to world:set)
local Health = world:component()
local h = world:entity()
world:set(h, Health, 100)
for _, hp in world:query(Health) do
	hp = hp - 1 -- assignment to the loop variable, not a store
end
print("Q2 scalar after loop-assign (unchanged):", world:get(h, Health))

-- iterator protocol: plain function iterator returning (entity, ...)
local iter = world:query(Position):iter()
local e2, v = iter()
print("Q2 iter returns entity,value:", e2 == e, v ~= nil)
