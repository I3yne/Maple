--!strict
-- SignalPlus returns a constructor function, not a module with .new.
-- Copied from Mint runtime/Signal.luau (O-19/D044): the require is
-- adapted to this repository/output layout (runtime sits beside
-- `vendor/`, two levels up — same shape as `binding.luau`'s jecs require).
local createSignal = require("../../vendor/signalplus/source")
export type Signal<Parameters...> = createSignal.Signal<Parameters...>
local function new<Parameters...>(): Signal<Parameters...>
    return createSignal() :: any
end
return { new = new }
