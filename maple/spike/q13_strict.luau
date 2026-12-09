--!strict
-- Q13: does generated --!strict code using jecs analyze cleanly with luau-lsp?
local jecs = require("../../vendor/jecs/src/jecs")
local world: jecs.World = jecs.world()
local Position = world:component() :: jecs.Id<{ x: number, y: number }>
local e = world:entity()
world:set(e, Position, { x = 1, y = 2 })
local p = world:get(e, Position)
if p then
	local n: number = p.x + p.y
	print(n)
end
for ent, pos in world:query(Position) do
	pos.x += 1
	print(ent, pos.x)
end
