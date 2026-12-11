--!strict
-- Maple event buffers (Round 0 M4 prototype).
--
-- Justifies itself by O-08 (owner-accepted): every event type lives in a
-- double buffer that rotates at the end of the HOME schedule (the first
-- `on <Event>` block in the @schedule file), and every `for ev in events X`
-- site keeps its own cursor, so each reader sees each event exactly once even
-- if its schedule ticks at another rate. Known downside (owner-noted): one
-- cursor variable per reader site; an event lives up to two home ticks
-- (test T2 pins that).
--
-- Model: events get monotonically increasing sequence numbers. Two slots:
-- `read` (survived the last rotation) and `write` (posted since). Readers
-- hold an absolute cursor (next sequence to deliver); iteration walks read
-- then write. A rotation drops the old read slot entirely (that is the second
-- tick of an event's life) and promotes write to read.
--
-- M0 evidence: Q1 (payload fields are plain values/numbers), Q10 (payload
-- tables are stored by reference — the reader sees the same table).

local EventStore = {}
EventStore.__index = EventStore
EventStore.Reader = {}
EventStore.Reader.__index = EventStore.Reader

type Entry = { seq: number, payload: any }

type Buffer = {
	write: { Entry },
	read: { Entry },
	nextSeq: number, -- sequence number the next post will get (1-based)
}

export type Reader = typeof(setmetatable({} :: {
	store: any,
	event: string,
	cursor: number,
}, EventStore.Reader))

export type EventStore = typeof(setmetatable({} :: {
	buffers: { [string]: Buffer },
}, EventStore))

function EventStore.new(): EventStore
	-- Literal init + explicit return type: under the new solver the
	-- metatable idiom without an annotation degrades to `{}` and every
	-- call site in generated code then fails. M3 typecheck fix.
	local self: EventStore = setmetatable({ buffers = {} } :: { buffers: { [string]: Buffer } }, EventStore)
	return self
end

function EventStore.declare(self: EventStore, name: string)
	if self.buffers[name] then
		error(`event '{name}' is already declared`, 2)
	end
	self.buffers[name] = { write = {}, read = {}, nextSeq = 1 }
end

function EventStore.post(self: EventStore, name: string, payload: any)
	local buf = self.buffers[name]
	if not buf then
		error(`event '{name}' is not declared`, 2)
	end
	table.insert(buf.write, { seq = buf.nextSeq, payload = payload })
	buf.nextSeq += 1
end

-- Home-schedule rotation (O-08): the old read slot dies, write becomes read.
function EventStore.rotate(self: EventStore, name: string)
	local buf = self.buffers[name]
	if not buf then
		error(`event '{name}' is not declared`, 2)
	end
	buf.read = buf.write
	buf.write = {}
end

function EventStore.reader(self: EventStore, name: string, _site: string): Reader
	local buf = self.buffers[name]
	if not buf then
		error(`event '{name}' is not declared`, 2)
	end
	-- A reader starts at the current end: events posted before it exists are
	-- not its business (T4); events posted after are, immediately (T1).
	return setmetatable({ store = self, event = name, cursor = buf.nextSeq }, EventStore.Reader)
end

function EventStore.Reader.iter(self: Reader): () -> any?
	local store = self.store :: any
	local event = self.event
	return function()
		local buf = store.buffers[event]
		-- walk read slot first, then write; skip anything before the cursor
		for _, slot in { buf.read, buf.write } do
			for _, entry in slot do
				if entry.seq >= self.cursor then
					self.cursor = entry.seq + 1
					return entry.payload
				end
			end
		end
		return nil
	end
end

return EventStore
