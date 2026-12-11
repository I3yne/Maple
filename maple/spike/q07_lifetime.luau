-- Q7: entity lifetime — recycling, generations, existence APIs, deleting
-- entities that have relationships.
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Comp = world:component()

local e = world:entity()
local id1 = jecs.ECS_ID(e)
local gen1 = jecs.ECS_GENERATION(e)
world:set(e, Comp, 1)
world:delete(e)

local e2 = world:entity()
local id2 = jecs.ECS_ID(e2)
local gen2 = jecs.ECS_GENERATION(e2)
print("Q7 id reused after delete:", id1 == id2, "generation bumped:", gen2 > gen1, gen1, "->", gen2)
print("Q7 old handle exists:", world:exists(e), "contains:", world:contains(e))
print("Q7 new handle exists:", world:exists(e2), "contains:", world:contains(e2))
print("Q7 stale get on deleted entity:", tostring(world:get(e, Comp)))

-- get with a stale generation: entity_index lookup keyed by id, generation checked?
local ok, res = pcall(world.get, world, e, Comp)
print("Q7 get(deleted) does not error:", ok, "value:", tostring(res))

-- deleting an entity that has relationships (as target and as source)
local Rel = world:component()
local t = world:entity()
local holder = world:entity()
world:set(holder, jecs.pair(Rel, t), true)
world:add(holder, jecs.pair(jecs.ChildOf, t))
world:delete(t) -- default cleanup: Remove from holder
print("Q7 pairs removed from holder after target delete:",
	not world:has(holder, jecs.pair(Rel, t)),
	not world:has(holder, jecs.pair(jecs.ChildOf, t)))

-- DEBUG world assertions
local dbg = jecs.world(true)
local de = dbg:entity()
dbg:delete(de)
local ok2, err2 = pcall(function()
	dbg:get(de, de)
end)
print("Q7 debug world asserts on stale use:", ok2 == false, err2 ~= nil)
