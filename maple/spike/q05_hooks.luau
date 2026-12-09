-- Q5: component hooks — names, signatures, ordering; does in-place table
-- mutation fire the changed hook, or only an explicit set?
local jecs = require("../../vendor/jecs/src/jecs")
local world = jecs.world()
local Pos = world:component()

local log = {}
world:set(Pos, jecs.OnAdd, function(e, id, data)
	table.insert(log, `add:{data.x}`)
end)
world:set(Pos, jecs.OnChange, function(e, id, data)
	table.insert(log, `change:{data.x}`)
end)
world:set(Pos, jecs.OnRemove, function(e, id, delete)
	table.insert(log, `remove:{tostring(delete)}`)
end)

local e = world:entity()
world:set(e, Pos, { x = 1 }) -- add
world:set(e, Pos, { x = 2 }) -- change (explicit set)
-- in-place mutation of the stored table:
local stored = world:get(e, Pos)
stored.x = 99
print("Q5 log after add/set/in-place:", table.concat(log, " "))
print("Q5 in-place mutation fired change hook:",
	string.find(table.concat(log, " "), "change:99") ~= nil)

-- signals API (world:added/changed/removed) — multiple listeners, ordering
local sig = {}
world:changed(Pos, function(_, _, data)
	table.insert(sig, `changed-signal:{data.x}`)
end)
world:changed(Pos, function(_, _, data)
	table.insert(sig, `second-listener:{data.x}`)
end)
world:set(e, Pos, { x = 3 })
print("Q5 signal listeners order:", table.concat(sig, " "))

-- hooks ordering: OnRemove of explicit remove vs delete
local order = {}
local Tag = world:component()
world:set(Tag, jecs.OnRemove, function(_, _, delete)
	table.insert(order, `OnRemove(delete={tostring(delete)})`)
end)
local e2 = world:entity()
world:add(e2, Tag)
world:remove(e2, Tag) -- delete=false
world:add(e2, Tag)
world:delete(e2) -- delete=true
print("Q5 OnRemove ordering:", table.concat(order, " "))
