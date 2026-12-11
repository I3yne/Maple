--!strict
-- Studio entry point (R1-M8 / O-22): boots the Maple client build.
-- `maple build main.mple -o out` must have run first (see STUDIO_CHECK.md).
local ReplicatedStorage = game:GetService("ReplicatedStorage")

local boot = require(ReplicatedStorage.Maple["boot-client"])
print("[first-game] booted, bundle keys:", tostring(boot))
-- Bootstrap (CODEGEN_NOTES §Startup): run the startup phases once,
-- before the first Heartbeat tick the scheduler connected above.
boot.scheduler:runStartup()
