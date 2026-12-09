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
		-- fixture helper: a bare table standing in for an Instance
		return { ClassName = "Part", Name = instName }
	end
	return svc
end

return Harness
