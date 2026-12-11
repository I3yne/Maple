local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Tag = world:component()
local e = world:entity()
local added, changed = 0, 0
world:added(Tag, function() added += 1 end)
world:changed(Tag, function() changed += 1 end)
world:add(e, Tag)
print(`after add1: added={added} changed={changed} has={world:has(e, Tag)}`)
world:add(e, Tag)
print(`after add2: added={added} changed={changed}`)
world:set(e, Tag, true)
print(`after set(true): added={added} changed={changed} get={world:get(e, Tag)}`)
world:set(e, Tag, true)
print(`after set2: added={added} changed={changed}`)
-- tag slot value with set(true):
for ent, v in world:query(Tag) do print(`slot ent={ent} v={v}`) end
world:remove(e, Tag)
print(`after remove: has={world:has(e, Tag)}`)
