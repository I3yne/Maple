--!strict
-- Maple scheduler (Round 0 M4 prototype).
--
-- Justifies itself by M0 findings:
--   Q15a: Mint connects one RunService connection per event and dispatches
--          batches outside the event; Maple copies the *shape*, not Mint's
--          rank-then-name promise (O-05 / D009).
--   Q15b/Q15c: the usable event table (8 events, sides, args) comes from the
--          official docs fetched in the spike + Mint's Studio verification.
--   O-05:  phases are user-declared only; no promised order inside a phase;
--          the implementation sorts by (file path, line) for reproducibility.
--   O-08:  event-buffer rotation belongs to the home schedule tick (events.luau
--          owns the buffers; the scheduler calls the rotator after each tick).
--
-- The RunService seam is injected (real `game:GetService("RunService")` in
-- Roblox, a hand-made fake in Lune tests).

local Scheduler = {}
Scheduler.__index = Scheduler

export type Side = "server" | "client"

-- Events usable as schedule targets (spike Q15c table, decision D006).
-- sides: which sides may connect; args: handler argument names (documentation).
local USABLE_EVENTS: { [string]: { sides: { Side } } } = {
	Heartbeat = { sides = { "server", "client" } },
	PostSimulation = { sides = { "server", "client" } },
	PreAnimation = { sides = { "server", "client" } },
	PreSimulation = { sides = { "server", "client" } },
	Stepped = { sides = { "server", "client" } },
	PreRender = { sides = { "client" } },
	RenderStepped = { sides = { "client" } },
	Rollback = { sides = { "server", "client" } }, -- caveat D006: connects, never observed firing
}

-- Events the compiler must reject (Q15c): connect fails / security-blocked.
local UNUSABLE_EVENTS = { Misprediction = true, RobloxGuiFocusedChanged = true }

local STARTUP_PHASES = { "PreStartup", "Startup", "PostStartup", "Ready" }

type Handler = {
	orderKey: string, -- "(file path, line)" from the compiler; D009 sort key
	fn: (...any) -> (),
}

type State = {
	phaseOrder: { string }, -- declared order for this event (O-05: order BETWEEN phases is promised)
	handlers: { [string]: { Handler } },
	disabled: { [string]: boolean },
	fixed: { step: number, maxSteps: number, acc: number }?,
}

export type Scheduler = typeof(setmetatable({} :: {
	runService: any,
	side: Side,
	events: { [string]: State },
	startupOrder: { string },
	startupHandlers: { [string]: { Handler } },
	startupDone: boolean,
	connections: { RBXScriptConnection }?,
	onTickEnd: ((eventName: string) -> ())?, -- O-08 home-schedule rotation hook
}, Scheduler))

local function sortHandlers(list: { Handler })
	-- D009: reproducible order, promised nowhere (O-05).
	table.sort(list, function(a: Handler, b: Handler)
		return a.orderKey < b.orderKey
	end)
end

function Scheduler.new(opts: { runService: any, side: Side, onTickEnd: ((string) -> ())? }): Scheduler
	-- One literal (no `connections = nil`: under the new solver an
	-- explicit nil assignment types the field `nil`, which is not the
	-- declared `{ RBXScriptConnection }?`). M3 typecheck fix.
	local self: Scheduler = setmetatable(
		{
			runService = opts.runService,
			side = opts.side,
			events = {},
			startupOrder = {},
			startupHandlers = {},
			startupDone = false,
			connections = nil,
			onTickEnd = opts.onTickEnd,
		} :: {
			runService: any,
			side: Side,
			events: { [string]: State },
			startupOrder: { string },
			startupHandlers: { [string]: { Handler } },
			startupDone: boolean,
			connections: { RBXScriptConnection }?,
			onTickEnd: ((eventName: string) -> ())?,
		},
		Scheduler
	)
	return self
end

function Scheduler.declareEventName(eventName: string): boolean
	return USABLE_EVENTS[eventName] ~= nil
end

function Scheduler.isUnusable(eventName: string): boolean
	return UNUSABLE_EVENTS[eventName] == true
end

function Scheduler.declareEvent(self: Scheduler, eventName: string, phases: { string })
	if UNUSABLE_EVENTS[eventName] then
		error(`event '{eventName}' is not usable as a schedule target`, 2)
	end
	local spec = USABLE_EVENTS[eventName]
	if not spec then
		error(`'{eventName}' is not a RunService event Maple can schedule`, 2)
	end
	local allowed = false
	for _, s in spec.sides do
		if s == self.side then
			allowed = true
		end
	end
	if not allowed then
		error(`event '{eventName}' is not available on the '{self.side}' side`, 2)
	end
	if self.events[eventName] then
		error(`event '{eventName}' is already declared`, 2)
	end
	local seen: { [string]: boolean } = {}
	for _, p in phases do
		if seen[p] then
			error(`phase '{p}' is declared twice under '{eventName}'`, 2)
		end
		seen[p] = true
	end
	self.events[eventName] = {
		phaseOrder = table.clone(phases),
		handlers = {},
		disabled = {},
		fixed = nil,
	}
end

function Scheduler.declareStartup(self: Scheduler, phases: { string })
	for _, p in phases do
		table.insert(self.startupOrder, p)
	end
end

function Scheduler.register(self: Scheduler, phase: string, orderKey: string, fn: (...any) -> ())
	-- find the event that owns this phase
	local owner: State? = nil
	for _, state in self.events do
		for _, p in state.phaseOrder do
			if p == phase then
				owner = state
			end
		end
	end
	if not owner then
		if table.find(STARTUP_PHASES, phase) then
			error(`'{phase}' is a startup phase: use registerStartup`, 2)
		end
		error(`undeclared phase '{phase}' (declare it in the @schedule file)`, 2)
	end
	local list = owner.handlers[phase]
	if not list then
		list = {}
		owner.handlers[phase] = list
	end
	table.insert(list, { orderKey = orderKey, fn = fn })
	sortHandlers(list)
end

function Scheduler.registerStartup(self: Scheduler, phase: string, orderKey: string, fn: (...any) -> ())
	if not table.find(self.startupOrder, phase) then
		error(`'{phase}' is not a declared startup phase`, 2)
	end
	local list = self.startupHandlers[phase]
	if not list then
		list = {}
		self.startupHandlers[phase] = list
	end
	table.insert(list, { orderKey = orderKey, fn = fn })
	sortHandlers(list)
end

function Scheduler.disable(self: Scheduler, phase: string)
	local state = self:stateOf(phase)
	state.disabled[phase] = true
end

function Scheduler.enable(self: Scheduler, phase: string)
	local state = self:stateOf(phase)
	state.disabled[phase] = nil
end

function Scheduler.setFixed(self: Scheduler, phase: string, step: number, maxSteps: number)
	local state = self:stateOf(phase)
	state.fixed = { step = step, maxSteps = maxSteps, acc = 0 }
end

function Scheduler.stateOf(self: Scheduler, phase: string): State
	for _, state in self.events do
		for _, p in state.phaseOrder do
			if p == phase then
				return state
			end
		end
	end
	error(`undeclared phase '{phase}'`, 2)
end

-- One connection per event (Q15a shape). Handlers receive the event's
-- arguments unchanged (Q15b parameter lists).
function Scheduler.connect(self: Scheduler)
	if self.connections then
		return
	end
	-- Local first: the new solver does not narrow `self.connections`
	-- across statements, so inserting through the optional property
	-- fails. M3 typecheck fix.
	local connections: { RBXScriptConnection } = {}
	self.connections = connections
	for eventName, state in self.events do
		local connection = self.runService:Connect(eventName, function(...)
			self:tick(eventName, ...)
		end)
		table.insert(connections, connection)
		state.disabled = state.disabled -- keep
	end
end

function Scheduler.disconnect(self: Scheduler)
	for _, c in self.connections or {} do
		if typeof(c) == "table" and c.Disconnect then
			c:Disconnect()
		end
	end
	self.connections = nil
end

function Scheduler.tick(self: Scheduler, eventName: string, ...: any)
	local state = self.events[eventName]
	if not state then
		return
	end
	local varargs = { ... }
	for _, phase in state.phaseOrder do
		if not state.disabled[phase] then
			local handlers = state.handlers[phase]
			if handlers then
				local fixed: { step: number, maxSteps: number, acc: number }? = state.fixed
				if fixed and phase == self:fixedPhaseOf(state) then
					fixed.acc += (varargs[1] :: number?) or 0
					local steps = 0
					while fixed.acc >= fixed.step and steps < fixed.maxSteps do
						steps += 1
						fixed.acc -= fixed.step
						for _, h in handlers do
							local ok, err = pcall(h.fn, fixed.step)
							if not ok then
								warn(`scheduler: handler {h.orderKey} raised: {err}`)
							end
						end
					end
					if fixed.acc >= fixed.step then
						-- cap reached: discard the backlog, keep runs reproducible
						fixed.acc = 0
						warn("scheduler: fixed timestep backlog exceeded cap; time discarded")
					end
				else
					for _, h in handlers do
						local ok, err = pcall(h.fn, table.unpack(varargs))
						if not ok then
							warn(`scheduler: handler {h.orderKey} raised: {err}`)
						end
					end
				end
			end
		end
	end
	if self.onTickEnd then
		self.onTickEnd(eventName)
	end
end

-- Fixed timestep applies to every phase of the event when set via setFixed on
-- that event's state; the helper keeps tick() readable.
function Scheduler.fixedPhaseOf(self: Scheduler, state: State): string?
	-- the fixed config lives on the state; the first phase of the state uses it
	-- (the compiler emits one setFixed per event, applied to all its phases)
	if state.fixed then
		return state.phaseOrder[1]
	end
	return nil
end

function Scheduler.runStartup(self: Scheduler)
	if self.startupDone then
		return
	end
	self.startupDone = true
	for _, phase in self.startupOrder do
		local handlers = self.startupHandlers[phase]
		if handlers then
			for _, h in handlers do
				local ok, err = pcall(h.fn)
				if not ok then
					warn(`scheduler: startup {phase} handler {h.orderKey} raised: {err}`)
				end
			end
		end
	end
end

return Scheduler
