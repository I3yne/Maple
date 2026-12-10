--!strict
-- Golden-test harness (R0-09): hand-made fixtures shared by the M3 golden
-- tests. Everything here is a FIXTURE (fake RunService, fake
-- CollectionService) — no Roblox engine is present under Lune, and the tests
-- say so.

local Harness = {}

-- Fake RunService: one connection slot per event, `fire` invokes them.
export type FakeRunService = any

function Harness.fakeRunService(): FakeRunService
	local rs = { connections = {} :: { [string]: { (...any) -> () } } }
	function rs:Connect(event: string, fn: (...any) -> ())
		local list = self.connections[event] or {}
		table.insert(list, fn)
		self.connections[event] = list
		return { Disconnect = function() end }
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

-- Fake CollectionService with the GetInstanceAddedSignal/RemovedSignal shape.
function Harness.fakeCollectionService(): any
	local function signal()
		local s = { fns = {} :: { (...any) -> () } }
		function s:Connect(fn: (...any) -> ())
			table.insert(self.fns, fn)
			return { Disconnect = function() end }
		end
		function s:fire(...: any)
			for _, fn in self.fns do
				fn(...)
			end
		end
		return s
	end
	local svc = {
		tags = {} :: { [string]: { any } },
		added = {} :: { [string]: any },
		removed = {} :: { [string]: any },
	}
	function svc:GetInstanceAddedSignal(tag: string)
		self.added[tag] = self.added[tag] or signal()
		return self.added[tag]
	end
	function svc:GetInstanceRemovedSignal(tag: string)
		self.removed[tag] = self.removed[tag] or signal()
		return self.removed[tag]
	end
	function svc:AddTag(inst: any, tag: string)
		local list = self.tags[tag] or {}
		if not table.find(list, inst) then
			table.insert(list, inst)
			self.tags[tag] = list
			self:GetInstanceAddedSignal(tag):fire(inst)
		end
	end
	function svc:RemoveTag(inst: any, tag: string)
		local list = self.tags[tag] or {}
		local i = table.find(list, inst)
		if i then
			table.remove(list, i)
			self:GetInstanceRemovedSignal(tag):fire(inst)
		end
	end
	function svc:GetTagged(tag: string): { any }
		return self.tags[tag] or {}
	end
	function svc:getInstance(instName: string): any
		-- fixture helper: a fake Instance (D034/O-18: Destroying + IsDescendantOf
		-- so the binding can tell untag from destroy)
		local inst: any = { ClassName = "Part", Name = instName, inDataModel = true }
		inst.Destroying = signal()
		function inst:IsDescendantOf(_game: any): boolean
			return self.inDataModel
		end
		return inst
	end
	return svc
end

-- ---------------------------------------------------------------------------
-- Line-correspondence check (O-12 / SPEC §1.4; method documented in
-- docs/maple/CODEGEN_NOTES.md §Line correspondence).
--
-- Extracts the "logic blocks" of an input.mple (top-level `on ...` and
-- `observe ...` statements, closed by a column-0 `end`) and verifies that
-- every line carrying an identifier maps to a line at the SAME number in
-- expected.luau: non-blank, non-comment, sharing at least one non-keyword
-- identifier. Structure-only lines (`end`, `}` ...) are unconstrained, so a
-- rewrite may elide them; a SHIFTED or swapped body fails. Blocks without a
-- counter-part (none in this repo) fail on the first mapping line.
-- ---------------------------------------------------------------------------

local KEYWORDS = {}
for _, kw in
	{ "if", "then", "else", "elseif", "end", "do", "for", "while", "until", "repeat",
		"function", "local", "return", "and", "or", "not", "true", "false", "nil" }
do
	KEYWORDS[kw] = true
end

local function isBlankOrComment(line: string): boolean
	return line:match("^%s*$") ~= nil or line:match("^%s*%-%-") ~= nil
end

local function identifiers(line: string): { [string]: boolean }
	local ids: { [string]: boolean } = {}
	for word in line:gmatch("[A-Za-z_][A-Za-z0-9_]*") do
		if not KEYWORDS[word] then
			ids[word] = true
		end
	end
	return ids
end

local function splitLines(text: string): { string }
	local lines = {}
	for line in (text .. "\n"):gmatch("(.-)\n") do
		table.insert(lines, line)
	end
	return lines
end

-- Returns true when every logic line of `inputPath` maps onto `expectedPath`.
-- On failure returns false plus a human-readable reason.
function Harness.checkLines(inputPath: string, expectedPath: string): (boolean, string?)
	local fs = require("@lune/fs")
	local inLines = splitLines(fs.readFile(inputPath))
	local exLines = splitLines(fs.readFile(expectedPath))

	-- find blocks: open = `on ...` / `observe ...` at line start, close = `end` at col 0.
	-- Kind matters (CODEGEN_NOTES §Line correspondence):
	--   * phase handlers (`on Phase(...)`): the OPEN line is pinned by its
	--     orderKey — expected must contain `input.mple:<open>` — because the
	--     emitted sched:register statement is generated glue; its BODY still
	--     maps positionally.
	--   * hooks / lifecycle / phase-state / observe: the open line IS the
	--     emission site (world:added / Observer.new / ...) and maps
	--     positionally like every body line.
	local blocks = {} :: { { any } } -- { open, hookish }
	local i = 1
	while i <= #inLines do
		local line = inLines[i]
		if line:match("^on [%w_]") or line:match("^observe ") then
			local close = nil
			for j = i + 1, #inLines do
				if inLines[j]:match("^end$") then
					close = j
					break
				end
			end
			if close == nil then
				return false, `{inputPath}:{i}: block has no column-0 end`
			end
			local hookish = line:match("^observe ") ~= nil
				or line:match("^on add ") ~= nil
				or line:match("^on change ") ~= nil
				or line:match("^on remove ") ~= nil
				or line:match("^on construct ") ~= nil
				or line:match("^on destroy ") ~= nil
				or line:match("^on enable ") ~= nil
				or line:match("^on disable ") ~= nil
			table.insert(blocks, { i, hookish })
			i = close
		end
		i += 1
	end

	local expectedText = table.concat(exLines, "\n")
	for _, block in blocks do
		local open, hookish = block[1], block[2]
		if not hookish then
			-- phase handler: the register orderKey must cite this exact line
			if not expectedText:find(`input.mple:{open}"`, 1, true) then
				return false, `{expectedPath}: no orderKey pin for input line {open} ({inLines[open]})`
			end
		end
		local close = (function()
			for j = open + 1, #inLines do
				if inLines[j]:match("^end$") then
					return j
				end
			end
			return #inLines
		end)()
		local firstBody = hookish and open or (open + 1)
		for L = firstBody, close do
			local src = inLines[L]
			local ids = identifiers(src)
			local hasIdent = next(ids) ~= nil
			if hasIdent and not isBlankOrComment(src) then
				local dst = exLines[L]
				if dst == nil then
					return false, `{expectedPath}:{L}: missing (input line {L}: {src})`
				end
				if isBlankOrComment(dst) then
					return false, `{expectedPath}:{L}: blank/comment where input has logic (input line {L}: {src})`
				end
				local shared = false
				for id in identifiers(dst) do
					if ids[id] then
						shared = true
						break
					end
				end
				if not shared then
					return false, `{expectedPath}:{L}: no shared identifier (input: {src} | expected: {dst})`
				end
			end
		end
	end
	return true, nil
end

return Harness