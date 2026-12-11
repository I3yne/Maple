-- Golden test 13-registry: creation order is source order (ids increase),
-- worlds exist with the default marked, and resources follow the singleton
-- pattern per world (Q11): get before create is nil, set/get round-trips,
-- and the two worlds do not share the resource value.
local jecs = require("../../../vendor/jecs/src/jecs")
local Registry = require("./expected")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

local r = Registry.register()
check("13 source-order ids increase", r.Health < r.Hostile and r.Hostile < r.GameClock,
	`{r.Health},{r.Hostile},{r.GameClock}`)
check("13 default world marked", r.defaultWorld == "Main", tostring(r.defaultWorld))
check("13 both worlds exist", type(r.worlds.Main) == "table" and type(r.worlds.Lobby) == "table"
	and r.worlds.Main ~= r.worlds.Lobby)
local main = r.worlds.Main
local lobby = r.worlds.Lobby
check("13 resource get before create is nil", main:get(r.GameClock, r.GameClock) == nil)
main:set(r.GameClock, r.GameClock, { elapsed = 0, paused = false })
local clock = main:get(r.GameClock, r.GameClock)
check("13 resource set/get round-trips", clock ~= nil and clock.elapsed == 0 and clock.paused == false)
check("13 resources are per world (Q11)", lobby:get(r.GameClock, r.GameClock) == nil)

print(failures == 0 and "13 PASS" or `13 FAILURES: {failures}`)
if failures > 0 then
	error("13 failed", 0)
end
