-- Q14: anything else a compiler author must know that Q1-Q13 missed.
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local A = world:component()
local e = world:entity()

-- 1. world:set / add / remove / delete on a DEAD or unknown entity: silent no-op?
local dead = world:entity()
world:delete(dead)
local ok1 = pcall(world.set, world, dead, A, 1)
local ok2 = pcall(world.add, world, dead, A)
local ok3 = pcall(world.remove, world, dead, A)
local ok4 = pcall(world.delete, world, dead)
print("Q14 set/add/remove/delete on dead entity do not error:", ok1, ok2, ok3, ok4)
print("Q14 set on dead entity actually stored:", world:has(dead, A))

-- 2. world:get on entity without the component -> nil (not error)
print("Q14 get missing component:", tostring(world:get(e, A)))

-- 3. world:has on an unknown id
print("Q14 has on dead entity:", world:has(dead, A))

-- 4. tags: add without value; ecs_is_tag; get on tag returns nil?
local Tag = world:component()
world:add(e, Tag)
print("Q14 tag get returns:", tostring(world:get(e, Tag)), "has:", world:has(e, Tag))

-- 5. world:clear removes all components but keeps entity alive
local w2 = jecs.world()
local X, Y = w2:component(), w2:component()
local e2 = w2:entity()
w2:set(e2, X, 1)
w2:set(e2, Y, 2)
w2:clear(e2)
print("Q14 clear keeps entity:", w2:exists(e2), "components gone:",
	not w2:has(e2, X) and not w2:has(e2, Y))

-- 6. world:cleanup() exists (removes empty archetypes)
print("Q14 cleanup exists:", world.cleanup ~= nil)

-- 7. iterating a query twice on the same object: queries are re-iterable
local q = world:query(A)
local n1, n2 = 0, 0
for _ in q do
	n1 += 1
end
for _ in q do
	n2 += 1
end
print("Q14 query re-iterable:", n1 == n2, n1, n2)

-- 8. jecs.version / magic number
print("Q14 jecs.version:", tostring(jecs.version), "jecs exports world fn:", jecs.world ~= nil)

-- 9. error message shape for structural change inside OnRemove hook
local w3 = jecs.world(true) -- DEBUG
local P = w3:component()
local Dead = w3:component()
w3:set(P, jecs.OnRemove, function(ent)
	-- structural change inside OnRemove (forbidden per how_to/110)
	if w3:has(ent, Dead) then
		w3:remove(ent, Dead)
	end
end)
local e3 = w3:entity()
w3:set(e3, P, 1)
w3:add(e3, Dead)
local ok9, err9 = pcall(function()
	-- trigger OnRemove via remove(P) while Dead is present
	-- (the hook above only acts if Dead present)
	w3:remove(e3, P)
end)
print("Q14 structural change inside OnRemove: ok=", ok9, "err=", tostring(err9))

-- 10. pairs with a deleted component as first element are cleaned (covered Q6/Q7)
-- 11. world:each over an id (entity component instances)
local w4 = jecs.world()
local Z = w4:component()
local count = 0
for i = 1, 3 do
	w4:set(w4:entity(), Z, i)
end
for _ in w4:each(Z) do
	count += 1
end
print("Q14 each() count:", count)
