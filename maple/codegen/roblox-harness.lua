-- M1 (O-23) Roblox-target smoke harness: build a fake DataModel from a
-- Rojo project file, load the generated boot module through instance
-- requires (the `require(script.Parent...)` chains the Roblox target
-- emits), run startup and one scheduler tick with fake services, and
-- report. Driven by crates/maple-cli/tests/roblox_target.rs:
--
--   MAPLE_ROBOXY_OUT=<build out> MAPLE_ROBOXY_ROJO=<project.json>
--   [MAPLE_ROBOXY_BOOT=boot-client] lune run maple/codegen/roblox-harness.lua
--
-- Exit 0 = every check passed; any failed check errors loudly. `warn`
-- is shimmed to hard-error: the scheduler pcalls handlers and warn()s on
-- failure, so a warning during boot/tick is a test failure, not noise.
local fs = require("@lune/fs")
local serde = require("@lune/serde")
local process = require("@lune/process")

local outDir = assert(process.env.MAPLE_ROBOXY_OUT, "MAPLE_ROBOXY_OUT not set")
local rojoPath = assert(process.env.MAPLE_ROBOXY_ROJO, "MAPLE_ROBOXY_ROJO not set")
local bootName = process.env.MAPLE_ROBOXY_BOOT or "boot-client"

-- Fail loudly on any warn() (scheduler handler/startup errors surface
-- through warn after their pcall).
warn = function(...)
	local parts = {}
	for _, v in ipairs({ ... }) do
		parts[#parts + 1] = tostring(v)
	end
	error("warn called during boot/tick: " .. table.concat(parts, " "), 2)
end

-- Record prints so the test can assert the example handler ran.
local printed = {}
local realPrint = print
print = function(...)
	local parts = {}
	for _, v in ipairs({ ... }) do
		parts[#parts + 1] = tostring(v)
	end
	local line = table.concat(parts, " ")
	printed[#printed + 1] = line
	realPrint("[roblox-harness] " .. line)
end

-------------------------------------------------- fake instances ----
local Instance = {}
-- Roblox exposes children as instance properties (`replicatedStorage.Vendor`),
-- so a missing field falls through to the child table, then to methods.
Instance.__index = function(t, key)
	local child = rawget(t, "_children")[key]
	if child ~= nil then
		return child
	end
	return Instance[key]
end

local function new(class, name)
	return setmetatable(
		{ ClassName = class, Name = name, Parent = nil, _children = {}, _source = nil },
		Instance
	)
end

function Instance:_add(child)
	self._children[child.Name] = child
	child.Parent = self
	return child
end

function Instance:FindFirstChild(name)
	return self._children[name]
end

function Instance:WaitForChild(name)
	local child = self._children[name]
	assert(child, ("WaitForChild timeout: %s under %s"):format(name, self:GetFullName()))
	return child
end

function Instance:GetFullName()
	local parts, cur = {}, self
	while cur do
		table.insert(parts, 1, cur.Name)
		cur = cur.Parent
	end
	return table.concat(parts, ".")
end

-------------------------------------- services + the game global ----
-- The boot preamble and gen's require hop call game:GetService(...).
-- RunService/CollectionService are fakes; every other service comes
-- from the Rojo tree (ReplicatedStorage.Maple...).
local services = {}
local connections = {}
local GAME

local function fakeRunService()
	return {
		Connect = function(_, event, fn)
			local list = connections[event] or {}
			list[#list + 1] = fn
			connections[event] = list
			return { Disconnect = function() end }
		end,
	}
end

local function fakeCollectionService()
	local function signal()
		return { Connect = function() return { Disconnect = function() end } end }
	end
	return {
		GetTagged = function() return {} end,
		GetInstanceAddedSignal = signal,
		GetInstanceRemovedSignal = signal,
	}
end

GAME = {
	GetService = function(_, name)
		if name == "RunService" then
			return fakeRunService()
		elseif name == "CollectionService" then
			return fakeCollectionService()
		end
		local svc = services[name]
		assert(svc, ("no fake service %s (not in the Rojo tree)"):format(name))
		return svc
	end,
}

---------------------------------------------------- module loading ---
local cache = {}

local function loadModule(inst)
	if cache[inst] ~= nil then
		return cache[inst]
	end
	assert(inst._source, "require of non-module instance " .. inst:GetFullName())
	local src = fs.readFile(inst._source)
	local chunk = assert(loadstring(src))
	setfenv(
		chunk,
		setmetatable({ script = inst, require = loadModule, game = GAME }, { __index = getfenv() })
	)
	local ok, value = pcall(chunk)
	if not ok then
		cache[inst] = nil
		error(("module %s failed: %s"):format(inst:GetFullName(), tostring(value)), 2)
	end
	cache[inst] = value
	return value
end

------------------------------------------------- Rojo tree building --
local projectDir = rojoPath:match("^(.*)/[^/]+$") or "."

local function isModuleFile(path)
	return path:match("%.luau$") ~= nil or path:match("%.lua$") ~= nil
end

-- Mount a directory: init.luau makes the directory itself a ModuleScript
-- (Rojo module rules), otherwise a Folder of files/dirs.
local function mountDir(dir, parent, name)
	local root
	local initLuau = dir .. "/init.luau"
	local initLua = dir .. "/init.lua"
	if fs.isFile(initLuau) or fs.isFile(initLua) then
		root = new("ModuleScript", name or dir:match("([^/]+)$"))
		root._source = fs.isFile(initLuau) and initLuau or initLua
	else
		root = new("Folder", name or dir:match("([^/]+)$"))
	end
	if parent then
		parent:_add(root)
	end
	for _, entry in ipairs(fs.readDir(dir)) do
		local path = dir .. "/" .. entry
		if entry ~= "init.luau" and entry ~= "init.lua" then
			if fs.isDir(path) then
				mountDir(path, root)
			elseif fs.isFile(path) and isModuleFile(path) then
				local module = new("ModuleScript", entry:match("([^.]+)"))
				module._source = path
				root:_add(module)
			end
		end
	end
	return root
end

-- Attach one Rojo node (optional $path + child keys) under `parent`.
local function attach(parent, key, node)
	local target
	local path = node["$path"]
	if path then
		local abs = path:sub(1, 1) == "/" and path or (projectDir .. "/" .. path)
		if fs.isDir(abs) then
			target = mountDir(abs, parent, key)
		elseif fs.isFile(abs) then
			target = new("ModuleScript", key)
			target._source = abs
			parent:_add(target)
		else
			error(("$path not found: %s (from %s)"):format(abs, rojoPath))
		end
	else
		target = new("Folder", key)
		parent:_add(target)
	end
	for childKey, childNode in pairs(node) do
		if childKey ~= "$path" and type(childNode) == "table" then
			attach(target, childKey, childNode)
		end
	end
	return target
end

local project = serde.decode("json", fs.readFile(rojoPath))
assert(type(project) == "table" and type(project.tree) == "table", "Rojo project has no tree")
for serviceName, node in pairs(project.tree) do
	if type(node) == "table" then
		local service = new(serviceName, serviceName)
		services[serviceName] = service
		for key, child in pairs(node) do
			if key ~= "$path" and type(child) == "table" then
				attach(service, key, child)
			end
		end
	end
end

----------------------------------------------------------- checks ---
local failures = 0
local function check(name, cond, extra)
	if cond then
		print("ok   " .. name)
	else
		failures += 1
		print("FAIL " .. name .. (extra and (" :: " .. extra) or ""))
	end
end

-- The generated boot module, reached only through instance requires.
local mapleRoot = services.ReplicatedStorage
	and services.ReplicatedStorage:WaitForChild("Maple")
assert(mapleRoot, "ReplicatedStorage.Maple missing from the Rojo tree")
local bootInst = mapleRoot:WaitForChild(bootName)
local okBoot, bundleOrErr = pcall(loadModule, bootInst)
check("boot module loads through instance requires", okBoot, tostring(bundleOrErr))
if not okBoot then
	error(("roblox harness: boot failed: %s"):format(tostring(bundleOrErr)), 0)
end
local bundle = bundleOrErr
check("bundle.scheduler present", type(bundle.scheduler) == "table")
check("bundle.events present", type(bundle.events) == "table")
check("bundle.binding present", type(bundle.binding) == "table")

-- sched:connect() must have wired the fake RunService (Gen.build postlude).
local heartbeats = connections["Heartbeat"] or {}
check("RunService Heartbeat connected by sched:connect()", #heartbeats >= 1, tostring(#heartbeats))

-- Event-store evidence: the example's `on add Health` hook emits
-- Damaged during Startup; a reader created before startup sees it.
local reader = bundle.events:reader("Damaged", "roblox-harness")

-- Dispatch evidence: onTickEnd runs at the end of every Scheduler:tick.
local ticked = {}
bundle.scheduler.onTickEnd = function(event)
	ticked[#ticked + 1] = event
end

-- Startup: the host's bootstrap step runs the phases once after boot
-- (CODEGEN_NOTES §Startup, r10).
local okStartup, startupErr = pcall(bundle.scheduler.runStartup, bundle.scheduler)
check("runStartup completed", okStartup, tostring(startupErr))

local sawHostile = false
for _, line in ipairs(printed) do
	if line:find("hostile entered", 1, true) then
		sawHostile = true
	end
end
check(
	"startup observer printed hostile entered (hooks + world live)",
	sawHostile,
	table.concat(printed, " | ")
)

local damaged = 0
for _ in reader:iter() do
	damaged += 1
end
check("on add Health emitted Damaged during startup", damaged >= 1, tostring(damaged))

-- One scheduler tick, exactly as RunService would deliver it.
local okTick, tickErr = true, nil
if #heartbeats > 0 then
	okTick, tickErr = pcall(heartbeats[1], 1 / 60)
end
check("one Heartbeat tick ran without warn/error", okTick, tostring(tickErr))
local sawHeartbeatTick = false
for _, event in ipairs(ticked) do
	if event == "Heartbeat" then
		sawHeartbeatTick = true
	end
end
check("tick dispatched the Heartbeat event", sawHeartbeatTick, table.concat(ticked, ","))

if failures > 0 then
	error(("roblox harness: %d check(s) failed"):format(failures), 0)
end
print(
	("roblox boot ok: %s via instance requires, startup observers+events ran, one Heartbeat tick"):format(
		bootName
	)
)
