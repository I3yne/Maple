-- Q9: does jecs have a multi-term observer (a query's enter/leave)?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
print("Q9 world.observer method:", world.observer)
print("Q9 world.observe method:", world.observe)
print("Q9 world.onenter/onleave:", world.onenter, world.onleave)
-- per-component hooks and signals exist:
print("Q9 world.added/changed/removed exist:",
	world.added ~= nil, world.changed ~= nil, world.removed ~= nil)
-- Archetype-level events exist as constants; can a user subscribe?
print("Q9 jecs.ArchetypeCreate/Delete constants:",
	jecs.ArchetypeCreate ~= nil, jecs.ArchetypeDelete ~= nil)
-- the observable map is only populated by :cached() internally (source: query_cached
-- registers observers under EcsOnArchetypeCreate/Delete). No public registration
-- API is exported for it; test that setting the constant as a hook does nothing:
local A = world:component()
local B = world:component()
local fired = false
world:set(A, jecs.ArchetypeCreate, function()
	fired = true
end)
local e = world:entity()
world:set(e, A, 1)
world:set(e, B, 2)
print("Q9 user ArchetypeCreate hook fired on archetype creation:", fired)
-- cached queries DO receive archetype events (this is how the cache updates):
local q = world:query(A, B):cached()
local n = 0
for _ in q do
	n += 1
end
print("Q9 cached query sees entities (internal observer works):", n == 1)
