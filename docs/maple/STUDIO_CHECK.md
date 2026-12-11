# STUDIO_CHECK.md — run the example in Roblox Studio (O-22)

`examples/first-game/` is a small ECS game compiled by the real
compiler: movers, a hostile with health, an `on add` hook, two
`observe` handlers, an `event`, a schedule using **Heartbeat** and
**PreRender**, `@collection` on tagged Parts (including the renamed
`EnemyNPC` form), `@linked` on a `Part`, and a `Startup` hook.

**What is already verified without Studio (Round 1b M1, in the gate):**

- `maple build` (default Roblox target) produces instance requires —
  the output contains **no file-path requires** (asserted by
  `crates/maple-cli/tests/roblox_target.rs`);
- the same build **boots headless under Lune** against a fake DataModel
  built from this project's Rojo file: `boot-client` loads through
  instance requires, startup runs (`hostile entered: <n> hp 100`,
  `on add` emits `Damaged`), and one Heartbeat tick dispatches with no
  warnings (`maple/codegen/roblox-harness.lua`, 11 checks);
- `rojo build examples/first-game/default.project.json` succeeds
  (Rojo 7.7.0).

Everything below needs a real Studio session and is marked
**[not verified here]** — this workspace has no Studio. Report each
step as `ID: pass/fail/partial` plus the real text you saw.

## Steps

1. **S1 — build the project** (terminal, from the repo root):

   ```sh
   maple build examples/first-game/main.mple -o examples/first-game/out
   ```

   Expected: `maple build (roblox target): … -> …`, `1 boot module(s),
   7 runtime assets`, exit 0. *(Covered by the repo gate — including
   the default-Rojo-discovery variant and `rojo build`; if it fails,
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
   **Connect**. Expected: `ReplicatedStorage.Maple` (`gen`,
   `registry`, `boot-client`, `runtime` folder) and
   `ReplicatedStorage.Vendor` (`jecs`, `signalplus`) appear;
   `StarterPlayerScripts.MapleRunner` appears. **[not verified here]**
   (plugin sync).

5. **S5 — press play**: expected Output-window lines, in order:

   ```
   [first-game] booted, bundle keys: <table>
   hostile entered: <n> hp 100
   ```

   …and nothing else repeating (the runner calls
   `boot.scheduler:runStartup()` once; `Update` prints nothing; the
   scheduler's own `RunService` connection drives `Heartbeat`).
   **[not verified here]** (real RunService + plugin session).

6. **S6 — collection tag observer**: while playing, tag a `Part` in
   Workspace with the CollectionService tag `EnemyNPC`; expected
   `hostile entered: <n> hp …` only if that tagged part's entity gains
   Health (the example seeds entities itself, so this is
   informational). Untag / `:Destroy()` the Part → the observer's
   `hostile left: <n>` line (O-18). **[not verified here]**
   (CollectionService + Destroy detection, claims C27/C28).

## Studio-only facts

| What | Where it comes from | Verified without Studio? |
|---|---|---|
| Instance requires resolve through the Rojo tree | `rojo.rs` + `roblox_target` tests | **yes (M1, gate)** |
| Boot loads; startup phases run once; Heartbeat tick dispatches | `roblox-harness.lua` (fake DataModel) | **yes (M1, gate)** |
| `@collection` lookup-or-create + untag/destroy (O-18, C27/C28) | `maple/runtime/binding.luau`, SPEC §8.2 | no — S6 |
| `@linked` adopt-don't-recreate, despawn ↔ `:Destroy()` (O-07/O-18) | `maple/runtime/binding.luau`, SPEC §8.1 | no — S6 |
| `PreRender` phase actually firing per frame | Roblox RunService, SPEC Q15 | no — S5 (silent handler) |
| Startup hooks running before the first Update | `maple/runtime/scheduler.luau`, SPEC §10 | order yes (harness), real Studio no — S5 |
| Signal/event rotation across frames | `maple/runtime/events.luau` | `Damaged` emission yes (harness); multi-frame no |
| Rojo sync + plugin connect | Rojo docs | no — S3/S4 |

## Report template

```
S1: pass
S2: pass
S3: pass
S4: pass
S5: pass — <exact Output text>
S6: not reached / pass — <exact Output text>
```
