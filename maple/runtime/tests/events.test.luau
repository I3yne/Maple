-- Red-first test for maple/runtime/events.luau (M4; O-08 double buffer with
-- per-reader cursors).
local EventStore = require("../../runtime/events")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

-- T1: a reader sees each event exactly once even when it ticks at another rate
do
	local store = EventStore.new()
	store:declare("Damage")
	local r1 = store:reader("Damage", "site-a")
	local r2 = store:reader("Damage", "site-b")

	store:post("Damage", { amount = 1 })
	store:post("Damage", { amount = 2 })

	local a = {}
	for ev in r1:iter() do
		table.insert(a, ev.amount)
	end
	check("T1 first reader sees both", table.concat(a, ",") == "1,2", table.concat(a, ","))

	-- reader 2 has not ticked yet; its cursor is independent
	local b = {}
	for ev in r2:iter() do
		table.insert(b, ev.amount)
	end
	check("T1 second reader sees both once", table.concat(b, ",") == "1,2", table.concat(b, ","))

	-- after rotation (home schedule tick), old events are gone for late readers
	store:rotate("Damage")
	store:post("Damage", { amount = 3 })
	local c = {}
	for ev in r1:iter() do
		table.insert(c, ev.amount)
	end
	check("T1 reader does not re-see old events after rotate", table.concat(c, ",") == "3", table.concat(c, ","))
	local d = {}
	for ev in r2:iter() do
		table.insert(d, ev.amount)
	end
	-- r2 already consumed 1,2 in its first pass; after rotate it must see ONLY 3
	-- (each event exactly once per reader — the O-08 contract)
	check("T1 reader sees each event exactly once across rotations", table.concat(d, ",") == "3", table.concat(d, ","))
end

-- T2: an event lives up to two home ticks (O-08 downside): after TWO rotates
-- without a reader, events are dropped.
do
	local store = EventStore.new()
	store:declare("Ping")
	local r = store:reader("Ping", "site")
	store:post("Ping", {})
	store:rotate("Ping")
	store:rotate("Ping")
	local n = 0
	for _ in r:iter() do
		n += 1
	end
	check("T2 event dropped after two home ticks", n == 0, tostring(n))
end

-- T3: unknown event / unknown reader are errors
do
	local store = EventStore.new()
	local ok1 = pcall(function()
		store:post("Nope", {})
	end)
	local ok2 = pcall(function()
		store:reader("Nope", "x")
	end)
	check("T3 post to undeclared event errors", not ok1)
	check("T3 reader of undeclared event errors", not ok2)
end

-- T4: cursors advance independently; a reader created later starts at now
do
	local store = EventStore.new()
	store:declare("E")
	store:post("E", { id = 1 })
	local late = store:reader("E", "late")
	store:post("E", { id = 2 })
	local seen = {}
	for ev in late:iter() do
		table.insert(seen, ev.id)
	end
	check("T4 late reader starts at current cursor", table.concat(seen, ",") == "2", table.concat(seen, ","))
end

print(failures == 0 and "ALL EVENTS TESTS PASSED" or `EVENTS FAILURES: {failures}`)
if failures > 0 then
	error("events tests failed", 0)
end
