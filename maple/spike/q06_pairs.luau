-- Q6: pairs and relationships: pair, wildcard, built-in relations, cleanup
-- traits, exclusive, what happens to pairs when a target is deleted.
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Likes = world:component()
local targetA = world:entity()
local targetB = world:entity()
local e = world:entity()

local p = jecs.pair(Likes, targetA)
world:set(e, p, true)
print("Q6 pair is a number:", type(p) == "number")
print("Q6 pair query:", (function()
	local n = 0
	for ent, _ in world:query(jecs.pair(Likes, jecs.w)) do
		n += 1
	end
	return n
end)(), "(expect 1)")

-- exclusive relation: adding a second target replaces the first
local Rel = world:component()
world:add(Rel, jecs.Exclusive)
world:set(e, jecs.pair(Rel, targetA), true)
world:set(e, jecs.pair(Rel, targetB), true)
local t = world:target(e, Rel, 0)
print("Q6 exclusive keeps only latest target:", t == targetB,
	"old pair gone:", not world:has(e, jecs.pair(Rel, targetA)))

-- default cleanup when target deleted: Remove (pair disappears from e)
world:delete(targetB)
print("Q6 after target delete, pair still on e:", world:has(e, jecs.pair(Rel, targetB)))
print("Q6 target() after delete:", tostring(world:target(e, Rel, 0)))

-- OnDeleteTarget + Delete trait: entities with the pair get deleted
local Parent = world:component()
world:add(Parent, jecs.pair(jecs.OnDeleteTarget, jecs.Delete))
local p1 = world:entity()
local child = world:entity()
world:set(child, jecs.pair(Parent, p1), true)
world:delete(p1)
print("Q6 OnDeleteTarget=Delete removed child:", not world:exists(child))

-- ChildOf built-in + parent/children
local root = world:entity()
local kid = world:entity()
world:add(kid, jecs.pair(jecs.ChildOf, root))
print("Q6 ChildOf parent():", world:parent(kid) == root)
local found = 0
for _ in world:children(root) do
	found += 1
end
print("Q6 children() count:", found)
