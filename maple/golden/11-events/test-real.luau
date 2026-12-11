-- M5 real-output adaptation of test.luau (require swap + cursor
-- observability): the source's `for ev in events Damage` body is a comment,
-- so the real output has no `consumed` collector. The same contract — the
-- site cursor consumes each generation exactly once — is observed through
-- the exposed `bundle.cursors[1]`: after a tick the site cursor must be
-- empty (the handler's loop drained it); a reader that still saw events
-- would mean they were never consumed.
local Harness = require("../../codegen/golden_harness")
local jecs = require("../../../vendor/jecs/src/jecs")
local Gen = require("./11-events")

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

local function siteLeft(): number
	local n = 0
	for _ in bundle.cursors[1]:iter() do
		n += 1
	end
	return n
end

Gen.emitDamage(5)
Gen.emitDamage(7)
rs:fire("Heartbeat", 0.016) -- Update consumes 5,7; home tick rotates
check("r11 site consumed each event once", siteLeft() == 0, tostring(siteLeft()))

Gen.emitDamage(9)
rs:fire("Heartbeat", 0.016)
check("r11 next generation consumed too", siteLeft() == 0, tostring(siteLeft()))

print(failures == 0 and "r11 PASS" or `r11 FAILURES: {failures}`)
if failures > 0 then
	error("r11 failed", 0)
end
