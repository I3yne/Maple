-- M5 real-output adaptation of test.luau (require swap + query
-- instrumentation): the source's loop bodies are comments, so the real
-- output cannot fill the `counters` table (expected.luau's bodies are
-- hand-written instrumentation). Visit counts are observed instead by
-- wrapping `world.query` so every query chain the handler builds counts
-- its iterations, in source order:
--   1 cached (a,d,f)  2 filter+optional (a,c,f)  3 read/without (a,d,f)
--   4 const/with (a,f)
-- The optional/keyword Shield set-vs-nil split lived in expected's bodies
-- and is unobservable from comment bodies; Q4's contract — Shield is NOT
-- a query term — is proven by loop 2 visiting all three matches (a, c, f)
-- rather than only Shield-bearing `a` (GOLDEN_DIFF).
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./16-query-ops")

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
local Position = world:component()
local Velocity = world:component()
local Shield = world:component()
local Enemy = world:component()
local Dead = world:component()

local a = world:entity() -- cached + filter + shielded
world:set(a, Position, { x = 0, y = 0, z = 0 })
world:set(a, Velocity, { x = 5, y = 0, z = 0 })
world:set(a, Enemy, true)
world:set(a, Shield, 10)
local b = world:entity() -- cached but Dead -> excluded
world:set(b, Position, { x = 1, y = 0, z = 0 })
world:set(b, Velocity, { x = 1, y = 0, z = 0 })
world:set(b, Dead, true)
local c = world:entity() -- filter only, no Shield, no Velocity
world:set(c, Position, { x = 2, y = 0, z = 0 })
world:set(c, Enemy, true)
local d = world:entity() -- cached only, no Enemy
world:set(d, Position, { x = 3, y = 0, z = 0 })
world:set(d, Velocity, { x = 2, y = 0, z = 0 })
local f = world:entity() -- keyword-form loops: has Velocity+Enemy, no Shield
world:set(f, Position, { x = 4, y = 0, z = 0 })
world:set(f, Velocity, { x = 7, y = 0, z = 0 })
world:set(f, Enemy, true)

-- --- query instrumentation -------------------------------------------
local counts: { [number]: number } = {}
local qi = 0
local origQuery = (world :: any).query
local function wrap(target: any, myi: number): any
	-- Luau's for-in reads `__iter` RAW off the metatable (jecs:
	-- `Query.__iter = query_iter`), so it must sit on `mt`, not behind
	-- `__index`; chain methods still resolve through `__index`.
	local mt: any = {}
	mt.__iter = function()
		local f = target.__iter(target)
		return function()
			local packed = table.pack(f())
			if packed.n > 0 and packed[1] ~= nil then
				counts[myi] += 1
			end
			return table.unpack(packed, 1, packed.n)
		end
	end
	mt.__index = function(_, k)
		local m = target[k]
		if type(m) == "function" then
			return function(_self, ...)
				local r = m(target, ...)
				return wrap(r, myi)
			end
		end
		return m
	end
	return setmetatable({}, mt)
end
;(world :: any).query = function(w: any, ...)
	qi += 1
	local myi = qi
	counts[myi] = 0
	return wrap(origQuery(w, ...), myi)
end
-- ----------------------------------------------------------------------

local rs = Harness.fakeRunService()
Gen.build(world, rs, {
	Position = Position, Velocity = Velocity, Shield = Shield, Enemy = Enemy, Dead = Dead,
})
qi = 0
rs:fire("Heartbeat", 0.016)

check("16 cached loop visits a, d and f", counts[1] == 3, tostring(counts[1]))
check("16 filter loop visits a, c and f", counts[2] == 3, tostring(counts[2]))
check("16 optional loop visits a, c, f (Shield not a query term)", counts[2] == 3, tostring(counts[2]))
check("16 keyword read/without loop", counts[3] == 3, tostring(counts[3]))
check("16 keyword const/with loop", counts[4] == 2, tostring(counts[4]))
check("16 in-place mutation applied", world:get(a, Position).x == 5, tostring(world:get(a, Position).x))
check("16 excluded entity untouched", world:get(b, Position).x == 1, tostring(world:get(b, Position).x))

print(failures == 0 and "16 PASS" or `16 FAILURES: {failures}`)
if failures > 0 then
	error("16 failed", 0)
end
