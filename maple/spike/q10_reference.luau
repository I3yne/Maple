-- Q10: is a table passed to set stored by reference; does get return the
-- same reference?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Pos = world:component()
local e = world:entity()
local tbl = { x = 1 }
world:set(e, Pos, tbl)
local got = world:get(e, Pos)
print("Q10 get returns same reference:", rawequal(tbl, got))
got.x = 42
print("Q10 mutating get() result changes stored value:", world:get(e, Pos).x == 42)
-- set with a new table replaces the reference
local tbl2 = { x = 7 }
world:set(e, Pos, tbl2)
print("Q10 second set replaces reference:", rawequal(world:get(e, Pos), tbl2),
	not rawequal(world:get(e, Pos), tbl))
-- scalar components are values, not references
local Hp = world:component()
world:set(e, Hp, 10)
local v = world:get(e, Hp)
v = 99
print("Q10 scalar is a copy (unchanged):", world:get(e, Hp) == 10)
