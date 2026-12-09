-- Q12: is it safe to set/add/remove/delete while iterating a query?
-- The draft does `e.remove(Burning)` inside a loop. Exact observed behaviour.
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local A = world:component()
local B = world:component()

-- Case 1: remove the queried component from the CURRENT entity mid-loop
local ents = {}
for i = 1, 5 do
	local e = world:entity()
	world:set(e, A, i)
	world:set(e, B, true)
	table.insert(ents, e)
end
local visited = {}
local removed = 0
for e, v in world:query(A) do
	table.insert(visited, e)
	if removed == 0 then
		removed += 1
		world:remove(e, A) -- structural change of the current entity
	end
end
print("Q12 case1 visited count:", #visited, "(entity removed from query mid-loop)")
print("Q12 case1 removed entity visited again in same loop:",
	(function()
		local first = visited[1]
		local c = 0
		for _, x in visited do
			if x == first then
				c += 1
			end
		end
		return c > 1
	end)())

-- Case 2: despawn the current entity mid-loop
local w2 = jecs.world()
local C = w2:component()
for i = 1, 4 do
	local e = w2:entity()
	w2:set(e, C, i)
end
local vis2, deleted = {}, 0
for e in w2:query(C) do
	table.insert(vis2, e)
	if deleted == 0 then
		deleted += 1
		w2:delete(e)
	end
end
print("Q12 case2 despawn current: visited", #vis2, "of 4, error:", "none")

-- Case 3: add a DIFFERENT component to the current entity mid-loop
local w3 = jecs.world()
local D, E = w3:component(), w3:component()
for i = 1, 4 do
	local e = w3:entity()
	w3:set(e, D, i)
end
local vis3, added = {}, 0
for e in w3:query(D) do
	table.insert(vis3, e)
	if added == 0 then
		added += 1
		w3:set(e, E, true) -- moves current entity to a new archetype
	end
end
print("Q12 case3 add-other-component: visited", #vis3, "of 4")

-- Case 4: CREATE a new matching entity mid-loop (does it join this loop?)
local w4 = jecs.world()
local F = w4:component()
for i = 1, 3 do
	w4:set(w4:entity(), F, i)
end
local vis4, made = {}, 0
for e in w4:query(F) do
	table.insert(vis4, e)
	if made == 0 then
		made += 1
		w4:set(w4:entity(), F, 99) -- new matching entity
	end
end
print("Q12 case4 create-matching-mid-loop: visited", #vis4, "(3 or 4 shows whether new entity joined)")

-- Case 5: set an existing value on the current entity (non-structural)
local w5 = jecs.world()
local G = w5:component()
for i = 1, 3 do
	w5:set(w5:entity(), G, i)
end
local sum = 0
for e, v in w5:query(G) do
	sum += v
	w5:set(e, G, v * 10) -- same archetype, column update
end
print("Q12 case5 set-same-component sum:", sum, "(3 => loop not disturbed)")

-- Case 6: cached query + structural change of current entity
local w6 = jecs.world()
local H = w6:component()
for i = 1, 4 do
	w6:set(w6:entity(), H, i)
end
local q = w6:query(H):cached()
local vis6 = {}
for e in q do
	table.insert(vis6, e)
	w6:remove(e, H)
end
print("Q12 case6 cached + remove-current: visited", #vis6, "of 4")
