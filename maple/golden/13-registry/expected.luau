--!strict
-- GOLDEN OUTPUT (hand-written, B3c) for maple/golden/13-registry/input.mple.
-- The generated registry (SPEC §2.1, Q8): world statements become world
-- constructors; component/tag/resource declarations become ids created in
-- SOURCE ORDER across files (world.mple first, then main.mple) — the same
-- order every run => the same ids (Q8/C19). This is a separate generated
-- file, so it has no line-correspondence obligation (SPEC §1.4 rule 4).
local jecs = require("../../../vendor/jecs/src/jecs")

local Registry = {}

function Registry.register()
	-- @world file: worlds first (source order), default marked
	local worlds = {
		Main = jecs.world(),
		Lobby = jecs.world(),
	}
	-- main.mple declarations, in source order; ids are global to the jecs
	-- id space, so any world's :component() creates the same kind of id (Q8)
	local Health = worlds.Main:component()
	local Hostile = worlds.Main:component()
	local GameClock = worlds.Main:component()
	return {
		worlds = worlds,
		defaultWorld = "Main",
		Health = Health,
		Hostile = Hostile,
		GameClock = GameClock,
	}
end

return Registry
