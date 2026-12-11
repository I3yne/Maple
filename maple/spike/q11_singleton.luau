-- Q11: how to store a singleton (resource) per world.
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
-- Pattern 1 (from vendor/jecs/how_to/005_entity_singletons.luau): the
-- component entity itself is the singleton's storage key.
local GameClock = world:component()
world:set(GameClock, GameClock, 0.5)
print("Q11 singleton get:", world:get(GameClock, GameClock))

-- Pattern 2: an ordinary entity holding one component (also works)
local Settings = world:component()
local res = world:entity()
world:set(res, Settings, { volume = 3 })
print("Q11 resource entity:", world:exists(res), world:get(res, Settings).volume)

-- each world has its own singleton storage (ids are per world)
local w2 = jecs.world()
print("Q11 other world singleton is nil:", tostring(w2:get(GameClock, GameClock)))
