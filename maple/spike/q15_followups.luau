-- Follow-ups: Q6 OnDeleteTarget anomaly, Q7 exists() semantics, Q3 empty
-- cache error, Q12 double-visit hazard, Q9 ArchetypeCreate error detail.
local jecs = require("../../vendor/jecs/src/jecs")

-- A. OnDeleteTarget=Delete: retry with explicit checks
local w = jecs.world()
local Parent = w:component()
w:add(Parent, jecs.pair(jecs.OnDeleteTarget, jecs.Delete))
local p1 = w:entity()
local child = w:entity()
w:set(child, jecs.pair(Parent, p1), true)
local p2 = w:entity()
w:delete(p2) -- control: delete an unrelated entity
print("A child exists before target delete:", w:exists(child), "contains:", w:contains(child))
w:delete(p1)
print("A after target delete: exists(child)=", w:exists(child),
	"contains(child)=", w:contains(child),
	"has pair=", w:has(child, jecs.pair(Parent, p1)))

-- A2. Same with ChildOf (built-in) and OnDeleteTarget=Delete
local w2 = jecs.world()
local Rel = w2:component()
w2:add(Rel, jecs.pair(jecs.OnDeleteTarget, jecs.Delete))
local t2 = w2:entity()
local kid = w2:entity()
w2:add(kid, jecs.pair(Rel, t2))
w2:delete(t2)
print("A2 custom relation target delete with Delete trait: kid alive =",
	w2:contains(kid), "has pair =", w2:has(kid, jecs.pair(Rel, t2)))

-- A3. ChildOf default: ChildOf has OnDeleteTarget=Delete built in?
local w3 = jecs.world()
local root = w3:entity()
local c1 = w3:entity()
w3:add(c1, jecs.pair(jecs.ChildOf, root))
w3:delete(root)
print("A3 ChildOf target delete (default?): c1 alive =", w3:contains(c1))

-- B. exists() vs contains() on a stale handle (generation-blind vs aware)
local w4 = jecs.world()
local C = w4:component()
local e = w4:entity()
w4:set(e, C, 1)
w4:delete(e)
local e2 = w4:entity() -- recycles the id with a new generation
print("B stale handle: exists=", w4:exists(e), "contains=", w4:contains(e),
	"| recycled: exists=", w4:exists(e2), "contains=", w4:contains(e2),
	"| same id:", jecs.ECS_ID(e) == jecs.ECS_ID(e2))
w4:set(e, C, 99)
print("B set via stale handle is a no-op:", w4:get(e2, C) == 1)

-- C. caching a query with NO terms at all
local okC, errC = pcall(function()
	local wq = jecs.world()
	wq:query():cached()
end)
print("C cache of empty query errors:", okC == false, tostring(errC))

-- D. double-visit hazard: move current entity into an archetype that the
-- loop has not visited yet (non-cached query)
local w5 = jecs.world()
local P1, P2, P3 = w5:component(), w5:component(), w5:component()
-- archetype [P1] entities and [P1,P2] entities; move a [P1] entity into
-- [P1,P3] (a NEW archetype) — new archetypes are appended to the world's
-- archetype list; does the query snapshot include them?
local base = {}
for i = 1, 3 do
	local x = w5:entity()
	w5:set(x, P1, i)
	table.insert(base, x)
end
local visits = {}
for e in w5:query(P1) do
	visits[e] = (visits[e] or 0) + 1
	w5:set(e, P3, true) -- move into [P1,P3] (new archetype, also matches P1!)
end
local total, dbl = 0, 0
for e, c in visits do
	total += 1
	if c > 1 then
		dbl += 1
	end
end
print("D move-to-new-archetype matching same query: entities visited =",
	total, "(3 expected) double-visited =", dbl)

-- E. remove a component from ANOTHER (not current) entity mid-loop
local w6 = jecs.world()
local Q1 = w6:component()
local es = {}
for i = 1, 5 do
	local x = w6:entity()
	w6:set(x, Q1, i)
	table.insert(es, x)
end
local seen = {}
for e in w6:query(Q1) do
	seen[e] = (seen[e] or 0) + 1
	-- remove from the FIRST entity of the list (may be current or another)
	w6:remove(es[1], Q1)
end
local tot, d2 = 0, 0
for _, c in seen do
	tot += 1
	if c > 1 then
		d2 += 1
	end
end
print("E remove-other-mid-loop: visited =", tot, "double =", d2)

-- F. ArchetypeCreate user hook: exact error
local w7 = jecs.world()
local A = w7:component()
local okF, errF = pcall(function()
	w7:set(A, jecs.ArchetypeCreate, function() end)
end)
print("F set(ArchetypeCreate, fn) on component errors:", okF == false, tostring(errF))
