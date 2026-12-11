# STUDIO_CHECK.md — run the example in Roblox Studio (O-22)

`examples/first-game/` is a small ECS game compiled by the real
compiler: movers, a hostile with health, an `on add` hook, two
`observe` handlers, an `event`, a schedule using **Heartbeat** and
**PreRender**, `@collection` on tagged Parts (including the renamed
`EnemyNPC` form), `@linked` on a `Part`, and a `Startup` hook.

Everything below that needs a real Studio session is marked
**[not verified here]** — this workspace has no Studio. Report each
step as `ID: pass/fail/partial` plus the real text you saw.

## Steps

1. **S1 — build the project** (terminal, from the repo root):

   ```sh
   maple build examples/first-game/main.mple -o examples/first-game/out
   ```

   Expected: `maple build: … -> …`, `1 boot module(s), 7 runtime
   assets`, exit 0. *(This is covered by the repo gate; if it fails,
   report the compiler error.)*

2. **S2 — install Rojo** (once): <https://rojo.space/docs/getting-started/installation/>
   — `cargo install rojo` or download the release binary.
   **[not verified here]** (tool install).

3. **S3 — serve the place**:

   ```sh
   cd examples/first-game
   rojo serve default.project.json
   ```

   Expected: Rojo prints the served path and waits. **[not verified
   here]** (Rojo behaviour).

4. **S4 — open Studio and connect**: Studio → the Rojo plugin →
   **Connect**. Expected: `ReplicatedStorage.Maple` (gen, registry,
   boot-client, runtime folder) and `ReplicatedStorage.Vendor` appear;
   `StarterPlayerScripts.MapleRunner` appears. **[not verified here]**
   (plugin sync).

5. **S5 — press Play**: expected Output-window lines, in order:

   ```
   [first-game] booted, bundle keys: <table>
   hostile entered: <n> hp 100
   ```

   …and nothing else repeating (the startup hook runs once; Update
   prints nothing). **[not verified here]** (runtime behaviour).

6. **S6 — first blocker to expect**: `gen.luau` requires its modules
   with file-path strings (`require("./runtime/scheduler")`). Roblox
   resolves `require` against **instances**, not file paths — if Play
   stops with a require error on `gen.luau`, that is the expected
   first blocker: report `S6: fail` with the exact error text. The
   fix (an instance-require target or a Rojo transform) is a follow-up
   decision, not implemented this round. **[not verified here]** (Roblox
   require semantics).

7. **S7 — if S6 passes**: tag a `Part` in Workspace with the
   CollectionService tag `EnemyNPC` while playing; expected
   `hostile entered: <n> hp …` only if that tag's entity gains Health
   (the example seeds entities itself, so this is informational).
   Untag / `:Destroy()` the Part → the observer's `hostile left: <n>`
   line (O-18). **[not verified here]** (CollectionService + Destroy
   detection, claims C27/C28).

## Studio-only facts (all [not verified here])

| What | Where it comes from |
|---|---|
| `@collection` lookup-or-create + untag/destroy (O-18, C27/C28) | `maple/runtime/binding.luau`, SPEC §8.2 |
| `@linked` adopt-don't-recreate, despawn ↔ `:Destroy()` (O-07/O-18) | `maple/runtime/binding.luau`, SPEC §8.1 |
| `PreRender` phase actually firing per frame | Roblox RunService, SPEC Q15 |
| Startup hooks running before the first Update | `maple/runtime/scheduler.luau`, SPEC §10 |
| Signal/event rotation across frames | `maple/runtime/events.luau` |
| Rojo sync + plugin connect | Rojo docs |

## Report template

```
S1: pass
S2: pass
S3: pass
S4: pass
S5: fail — <exact Output text>
S6: fail — <exact require error>
S7: not reached
```
