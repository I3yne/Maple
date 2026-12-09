-- Q8: component and tag creation — ids and their order; same order in every
-- world; how a registry file can fix them.
local jecs = require("../../vendor/jecs/src/jecs")

local w1 = jecs.world()
local A1 = w1:component()
local B1 = w1:component()
local C1 = w1:component()
print("Q8 w1 component ids:", jecs.ECS_ID(A1), jecs.ECS_ID(B1), jecs.ECS_ID(C1))

local w2 = jecs.world()
local A2 = w2:component()
local B2 = w2:component()
local C2 = w2:component()
print("Q8 w2 same order gives same ids:",
	jecs.ECS_ID(A1) == jecs.ECS_ID(A2)
		and jecs.ECS_ID(B1) == jecs.ECS_ID(B2)
		and jecs.ECS_ID(C1) == jecs.ECS_ID(C2))

-- different registration order -> different ids for the same logical component
local w3 = jecs.world()
local B3 = w3:component()
local A3 = w3:component()
print("Q8 w3 reordered: A id differs:", jecs.ECS_ID(A1) ~= jecs.ECS_ID(A3),
	"B id differs:", jecs.ECS_ID(B1) ~= jecs.ECS_ID(B3))

-- entities vs components: world:entity() ids continue past the component range?
local e = w1:entity()
print("Q8 entity id:", jecs.ECS_ID(e), "component ids are in first 256:",
	jecs.ECS_ID(C1) < 256)

-- static/low ids: world:component() is documented as first 256; entity() not
local big = w1:entity()
print("Q8 later entity id:", jecs.ECS_ID(big))

-- pre-registration without a world (jecs.component + jecs.meta Name)
local P = jecs.component()
jecs.meta(P, jecs.Name, "PreReg")
local w4 = jecs.world()
print("Q8 preregistered id:", jecs.ECS_ID(P), "named:",
	w4:get(P, jecs.Name))
