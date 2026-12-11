-- Q3: does :cached() exist; when is it safe to create; when is it invalidated?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Position = world:component()
local Velocity = world:component()

print("Q3 Query.cached exists:", world:query(Position).cached ~= nil)

-- caching a query with only filters (no positive term) errors
local ok1, err1 = pcall(function()
	local Tag = world:component()
	world:query():with(Tag):cached()
end)
print("Q3 cache with only :with term:", ok1, err1)

-- caching before any entity exists: works?
local q = world:query(Position, Velocity):cached()
print("Q3 cache created with zero entities:", q ~= nil)

-- invalidation: new archetype created AFTER the cache must be visible
local e1 = world:entity()
world:set(e1, Position, { x = 0 })
world:set(e1, Velocity, { x = 0 })
local count = 0
for _ in q do
	count += 1
end
print("Q3 first pass count:", count)

local Mass = world:component() -- new component AFTER caching
local e2 = world:entity()
world:set(e2, Position, { x = 1 })
world:set(e2, Velocity, { x = 1 })
world:set(e2, Mass, 1)
count = 0
for _ in q do
	count += 1
end
print("Q3 after new entity+archetype count (expect 2):", count)

-- removing a component moves an entity out of the cached query
world:remove(e2, Velocity)
count = 0
for _ in q do
	count += 1
end
print("Q3 after remove count (expect 1):", count)

-- cached query also has :has / :iter / :archetypes?
print("Q3 cached has,iter,archetypes:", q.has ~= nil, q.iter ~= nil, q.archetypes ~= nil)
