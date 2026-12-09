-- Red-first test for maple/runtime/scheduler.luau (M4, plan M0/M4).
-- Runs against a FAKE RunService (hand-made fixture, labelled as such).
local Scheduler = require("../../runtime/scheduler")

local failures = 0
local function check(name: string, cond: boolean, extra: string?)
	if cond then
		print(`ok   {name}`)
	else
		failures += 1
		print(`FAIL {name}{extra and (" :: " .. extra) or ""}`)
	end
end

-- Hand-made fake RunService: one connection slot per event name.
local function fakeRunService()
	local rs = { connections = {} :: { [string]: { (...any) -> () } } }
	function rs:Connect(event: string, fn: (...any) -> ())
		local list = self.connections[event] or {}
		table.insert(list, fn)
		self.connections[event] = list
	end
	function rs:fire(event: string, ...: any)
		for _, fn in self.connections[event] or {} do
			fn(...)
		end
	end
	function rs:count(event: string): number
		return #(self.connections[event] or {})
	end
	return rs
end

-- T1: declare events + phases, register handlers, tick runs them in phase order
-- then in reproducible (path,line) order inside a phase.
do
	local rs = fakeRunService()
	local sched = Scheduler.new({ runService = rs, side = "server" })
	sched:declareEvent("Heartbeat", { "Update", "Late" })
	sched:declareStartup({ "PreStartup", "Startup", "PostStartup", "Ready" })

	local order = {}
	sched:register("Late", "b.mple:10", function() table.insert(order, "late-b") end)
	sched:register("Late", "a.mple:5", function() table.insert(order, "late-a") end)
	sched:register("Update", "a.mple:2", function() table.insert(order, "update-a") end)
	sched:connect()
	check("T1 one connection per event", rs:count("Heartbeat") == 1)

	sched:tick("Heartbeat", 0.016)
	check(
		"T1 phase order then (path,line) order inside phase",
		table.concat(order, ",") == "update-a,late-a,late-b",
		table.concat(order, ",")
	)

	-- dt reaches handlers as first argument
	local seenDt = nil
	sched:register("Update", "a.mple:3", function(dt: number)
		seenDt = dt
	end)
	sched:tick("Heartbeat", 0.5)
	check("T1 handler receives dt", seenDt == 0.5, tostring(seenDt))
end

-- T2: side validation — PreRender/RenderStepped are client-only.
do
	local rs = fakeRunService()
	local okServer, errServer = pcall(function()
		local s = Scheduler.new({ runService = rs, side = "server" })
		s:declareEvent("PreRender", { "Render" })
	end)
	local okClient = pcall(function()
		local s = Scheduler.new({ runService = rs, side = "client" })
		s:declareEvent("PreRender", { "Render" })
	end)
	check("T2 PreRender on server errors", not okServer, tostring(errServer))
	check("T2 PreRender on client is fine", okClient)

	-- and an unusable event is rejected at runtime too (compiler is first line)
	local okM, errM = pcall(function()
		local s = Scheduler.new({ runService = rs, side = "client" })
		s:declareEvent("Misprediction", { "X" })
	end)
	check("T2 Misprediction rejected", not okM, tostring(errM))
end

-- T3: enable/disable
do
	local rs = fakeRunService()
	local sched = Scheduler.new({ runService = rs, side = "server" })
	sched:declareEvent("Heartbeat", { "Update" })
	local n = 0
	sched:register("Update", "f:1", function() n += 1 end)
	sched:connect()
	sched:tick("Heartbeat", 0.1)
	sched:disable("Update")
	sched:tick("Heartbeat", 0.1)
	local afterDisable = n
	sched:enable("Update")
	sched:tick("Heartbeat", 0.1)
	check("T3 disable stops, enable resumes", afterDisable == 1 and n == 2, `{afterDisable}/{n}`)
end

-- T4: fixed timestep with a cap on catch-up steps
do
	local rs = fakeRunService()
	local sched = Scheduler.new({ runService = rs, side = "server" })
	sched:declareEvent("Heartbeat", { "Sim" })
	local steps = 0
	sched:register("Sim", "f:1", function() steps += 1 end)
	sched:setFixed("Sim", 1 / 60, 3)
	sched:connect()
	-- 10 frames' worth of time in one tick: capped at 3 steps, time discarded
	sched:tick("Heartbeat", 10 / 60)
	check("T4 catch-up capped at 3", steps == 3, tostring(steps))
	sched:tick("Heartbeat", 1 / 60)
	check("T4 accumulator reset after cap", steps == 4, tostring(steps))
	-- small dt accumulates without firing
	sched:tick("Heartbeat", 1 / 120)
	check("T4 sub-step accumulates", steps == 4, tostring(steps))
	sched:tick("Heartbeat", 1 / 120)
	check("T4 two sub-steps fire once", steps == 5, tostring(steps))
end

-- T5: startup phases run once, in order, with error isolation
do
	local rs = fakeRunService()
	local sched = Scheduler.new({ runService = rs, side = "server" })
	sched:declareStartup({ "PreStartup", "Startup", "PostStartup", "Ready" })
	local ran = {}
	sched:registerStartup("Ready", "z.mple:1", function() table.insert(ran, "ready-z") end)
	sched:registerStartup("PreStartup", "a.mple:1", function() table.insert(ran, "pre-a") end)
	sched:registerStartup(
		"Startup",
		"b.mple:1",
		function() error("boom") end
	)
	sched:registerStartup("Startup", "b.mple:2", function() table.insert(ran, "startup-b2") end)
	sched:runStartup()
	check(
		"T5 startup order + error isolation",
		table.concat(ran, ",") == "pre-a,startup-b2,ready-z",
		table.concat(ran, ",")
	)
	local again = #ran
	sched:runStartup()
	check("T5 startup is once-only", #ran == again, tostring(#ran))
end

-- T6: fixed timestep handler receives the fixed dt, not the frame dt
do
	local rs = fakeRunService()
	local sched = Scheduler.new({ runService = rs, side = "server" })
	sched:declareEvent("Heartbeat", { "Sim" })
	local dts = {}
	sched:register("Sim", "f:1", function(dt: number) table.insert(dts, dt) end)
	sched:setFixed("Sim", 0.1, 5)
	sched:connect()
	sched:tick("Heartbeat", 0.25) -- two fixed steps (0.1 each), remainder kept
	check("T6 fixed dt passed", #dts == 2 and dts[1] == 0.1 and dts[2] == 0.1, table.concat(dts, ","))
end

print(failures == 0 and "ALL SCHEDULER TESTS PASSED" or `SCHEDULER FAILURES: {failures}`)
if failures > 0 then
	error("scheduler tests failed", 0)
end
