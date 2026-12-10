-- Golden test 20-q15-schedule: exactly one connection per usable event;
-- each event's phase runs when fired; posts are visible immediately (reader
-- walks read then write slot — events.luau T1), and the home tick's rotation
-- drops the previous unread generation (O-08: events live up to two home
-- ticks).
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./expected")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

local world = jecs.world()
local rs = Harness.fakeRunService()
local bundle = Gen.build(world, rs, {})
local reader = bundle.events:reader("Tick", "20")

local usable = { "Heartbeat", "PostSimulation", "PreAnimation", "PreSimulation", "Stepped",
	"PreRender", "RenderStepped", "Rollback" }
local ids = { 1, 2, 3, 4, 5, 6, 7, 8 }

for i, ev in usable do
	check(`20 one connection for {ev}`, rs:count(ev) == 1, tostring(rs:count(ev)))
end

-- every phase runs when its event fires; posts are immediately readable
for i, ev in usable do
	rs:fire(ev, 0.016)
	local got = {}
	for e in reader:iter() do
		table.insert(got, e.id)
	end
	check(`20 {ev} phase ran (id {ids[i]})`, #got == 1 and got[1] == ids[i], table.concat(got, ","))
end

-- home rotation: an unread generation is dropped at the next home tick end
-- (first Heartbeat above already rotated; post again without reading)
rs:fire("Heartbeat", 0.016) -- posts seq N, rotates at tick end
rs:fire("Heartbeat", 0.016) -- posts seq N+1, rotates: seq N's slot is dropped
local got = {}
for e in reader:iter() do
	table.insert(got, e.id)
end
check("20 home rotation keeps only the latest unread generation", #got == 1 and got[1] == 1,
	table.concat(got, ","))

print(failures == 0 and "20 PASS" or `20 FAILURES: {failures}`)
if failures > 0 then
	error("20 failed", 0)
end
