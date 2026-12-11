# Maple specification (working spec)

This spec follows **`SPEC_DRAFT_v2.md`** — the owner's syntax source (F-02). The draft is
never edited; where this spec adds or tightens something the draft leaves open, the text is
tagged `[designed here]` or cites the decision (`D0xx`) that did it, and every such difference
from the draft is listed in **`SPEC_REBASE.md`** (one row per construct). Precedence when
things conflict: owner decisions in `ROUND0_INPUTS.md` (O-01..O-22, I-11, I-12) > spike facts
(`ROUND0_SPIKE.md`, tagged `[Qn]`) > the draft > everything else. The Round 0 reconstruction
("SPEC v1") survives only in git history.

## 0. Ground rules this spec depends on

- **No compiler in this round** (Round 0/0b): everything here is contract for Round 1.
- Every jecs/Roblox/Luau statement is tagged in the claims table (§14): `verified (Qn)` =
  spike run or source line in `ROUND0_SPIKE.md`; `unverified` = nobody has checked.
- Source extension `.mple` (I-04/O-11); output is readable Luau, one entrypoint per side
  (I-05); `EntityId` is a plain jecs number, never a handle object (Q1).
- Only plain Luau packages (Wally) — no Maple-shipping libraries (O-09).

## 1. Files, sides and the compilation model (draft §1)

### 1.1 File kinds and side markers

A Maple project is a tree of `.mple` files (plus plain Luau packages). Each file has exactly
one **kind**, decided by its first non-comment, non-blank line:

```ebnf
FileKind = "@world" | "@schedule" ;   (* everything else is an ordinary code file *)
```

**File sides (O-16, D025):** a side marker is `@server`, `@client` or `@shared` and, when
present, is the **first non-comment, non-blank line** of the file (after `--!strict`-style
directives) — the file-level analog of Mint's marker above `className`
(`docs/MINT/docs/LANGUAGE.md:9-11`; diagnostics `MINT0901`-`MINT0905` mirrored below). At
most one marker per file (`MAPLE0505`). **No marker means `@shared`** (compiled to both
sides; Mint's configurable `defaultSide` is deliberately not adopted — the draft fixes the
default). `@world` and `@schedule` files are inherently shared and must **not** carry a
marker (`MAPLE0508`) — D025; side rules for them are enforced on handler files (§7).

Ordinary Luau passthrough (`.luau` files) is unchanged from Mint's model.

### 1.2 Zero-overhead rewrite and the default world (O-02)

Method-style calls compile straight to jecs: `e.set(Comp, v)` → `world:set(e, Comp, v)`
(Q1: ids are numbers; Q10: `set` stores by reference). Any statement without `in <World>`
targets the **default world** — including when the compiler cannot tell which world `e` is
in (e.g. `e` is a function parameter): default world, never an error (O-02).

### 1.3 The comma rule (O-04, draft §1) — Maple braces only

- A `{ … }` written on **one line** must separate items with `,`.
- A `{ … }` spanning **several lines** may use `,` or not, everywhere.
- Luau tables and Luau syntax keep Luau's rules.

Applies to: entity bodies, query bodies, component/struct/event/relation bodies, `@world`
and `@schedule` blocks, `service { … }`, and any other Maple-owned brace.

### 1.4 Line correspondence (O-12; replaces v1's "kept where cheap")

Code that contains **user logic** — function bodies, `on` handlers, query loops, hook bodies,
expressions: anywhere a runtime error or debugger can land — is emitted with the **same line
numbers as the `.mple` source** (like Mint; Mint's own method and limits are studied with
evidence in `CODEGEN_NOTES.md` §Line correspondence). **Declarations are exempt** (`world`,
`tag`, `component`, `struct`, `resource`, `relation`, `event`, `entity` declarations and the
generated registry may be moved, merged or reformatted) — but exempt does **not** mean later
lines may shift: hoisting or expanding a declaration must not change the line number of any
user-logic line after it (padding or same-line emission). An `entity { … }` written inside a
function body counts as logic position-wise: whatever it expands to must not shift the
following lines. The check lives in the golden harness (B3) and must fail on a shifted
golden (mutation-tested).

### 1.5 Packages

Only plain Luau packages (Wally, vendored) are supported (O-09). No `.mple`-shipping
libraries, therefore no package story for the one-registry-per-project rule.

## 2. Declarations (draft §2)

### 2.1 The `@world` file (draft §2.1)

Exactly **one** file per project; inside it **only** `world` statements:

```maple
@world -- this file is the world file; nothing else may appear in it

world Main { default = true }
world Lobby
```

- Several worlds may be declared; `default = true` marks the main one; **the first world is
  the default** when none is marked (O-02's fallback at project level).
- **Compilation note (Q8, verified):** the compiler merges `@world`, `component` and `tag`
  declarations into one registry file so ids are created in a fixed order before any world
  exists — same order ⇒ same ids in every world (C8).
- Multi-world **use** is deferred (§11); the declaration syntax stays.

### 2.2 Components, tags and resources (draft §2.2)

```maple
component Velocity {
	x: number,
	y: number,
	z: number,
}
component Position { x: number, y: number, z: number }
component Health: number
tag Hostile

resource GameClock {
	elapsed: number,
	paused: boolean,
}
```

- `component` and `tag` are both components; a `tag` carries no data. One file is
  recommended, but the registry merges them wherever they sit (Q8).
- Component/resource/tag names **are type names** — they may not collide with other
  types or Roblox globals (O-07's constraint; this is why the built-in instance component
  is `InstanceRef`, D010).
- Two body forms: record `{ fields }` (multi-line ⇒ commas optional; one line ⇒ commas
  required, §1.3) or scalar `: Type`. `[designed here]` the scalar form is allowed for
  `resource` too (the draft shows only the record form; §8.4 already uses scalar
  components).
- **Resource creation:** `Main.resource(GameClock, { elapsed = 0, paused = false })` (O-06 —
  not `Main.add`). If the resource already exists it is a programming error: debug asserts,
  release keeps the old value (D019). **Read:** `Main.get(GameClock)` →
  `world:get(GameClock, GameClock)`, `nil` if absent; reading before creating is ordinary
  Luau nil behaviour — documented, not diagnosed (Q11).

### 2.3 Entity template (`struct`, draft §2.3)

```maple
struct Slime {
	Position
	Velocity
	Health
	Hostile
}
```

- A struct is a **template listing existing components/tags** — no field types, no defaults,
  no spawn. (v1's record-shaped struct is gone; `SPEC_REBASE.md` row 2.3.1.)
- **Name-only matching (O-01):** `entity slime { … }` is checked against `struct Slime`,
  ignoring the case of the first letter (`slime` ↔ `Slime`). Anonymous `entity { … }` is
  unchecked. An explicit annotation (`local e: Slime = entity { … }`) **does** check against
  that struct (D008): provided component values must fit the template — extra known
  components allowed; a template component may be missing only if it carries its own struct.
- `struct` acts as a type like Luau's `type`; it may live in any `.mple` file.

### 2.4 Relations (draft §5 declarations; kept here with the other declarations)

```maple
relation ChildOf
@exclusive relation Targeting
relation DealsDamage: number
```

- `@exclusive` (attribute **before** `relation`) maps to `jecs.Exclusive`
  (Q6: pairing a second target replaces the holder's previous pair).
- A relation with `: Type` stores that value on the pair (Q6: `jecs.pair` + `set`).
- Cleanup on target deletion uses **jecs defaults** (Q6/Q7: default removes pairs;
  built-in `ChildOf` deletes children) — **no cleanup attribute in Round 1** (O-14d).

### 2.5 Entity creation, composition, destruction (draft §2.4–2.5)

```maple
entity slime {
	Position = { x = 2, y = 1, z = 8 }
	Health = 200
	Hostile
}

entity shopkeeper in Lobby { -- Round 1: only the default world compiles (D020)
	Position = { x = 0, y = 0, z = 0 }
}

entity goblin { Health = 100, Position = { x = 0, y = 0, z = 0 } } -- one line ⇒ commas (§1.3)

local bullet: EntityId = entity {
	Position = { x = 0, y = 2, z = 2 }
}

Main.despawn(bullet)
e.despawn()   -- world from scope, else default (O-02)
```

- `entity` **spawns immediately** and evaluates to an `EntityId` (a plain number, Q1).
- Named entities are struct-checked by name (§2.3). Multi-world lists
  (`entity jack in Lobby, Main { … }`) parse; in Round 1 only the default world compiles —
  anything else is `MAPLE0509` (D020; syntax reserved per inputs §5).
- Composition (draft §2.5): `e.set(Comp, v)`, `e.add(Comp)`, `e.remove(Comp)`,
  `e.get(Comp)` (nil if absent), `e.has(Comp)`, plus world-direct
  `Main.set(e, Comp, v)` / `Main.add` / `Main.remove`. All rewrite to the entity's world
  with no overhead (§1.2; Q10 reference semantics).

## 3. Writing component values (draft §2.6; O-03, Q2, Q5, Q12)

```maple
for e, hp in query { Health } do
	hp -= 1 -- non-table component ⇒ rewritten to World:set(e, Health, hp - 1)
end

for e, pos, vel in query { Position, Velocity } do
	pos.x += vel.x * dt -- table component ⇒ in-place field write (Q2: stored by reference)
end
```

- **Non-table component** values assigned in a loop (`hp = …`, `hp -= 1`) are rewritten to a
  `set` on the right world (O-03); the explicit `e.set(Health, …)` form is always available.
  Assigning to a loop binding whose component type cannot be determined is `MAPLE0504`.
- **Table components** mutate in place — legitimate (Q2). But in-place writes do **not**
  fire `on change`; only `set` does (Q5). Where detectable (a table-field assignment to a
  query binding of a component that has an `on change` hook), the compiler warns
  `MAPLE0510` (D023, warning not error).
- **Mutation while iterating (Q12, D004):** editing/removing the *current* entity's
  components inside its own query loop is safe; mutating **another** entity mid-loop is
  unsafe (no deferral in jecs). Syntactic best-effort warning: `MAPLE0511`. Collect-then-
  apply (buffer the change, apply after the loop) is the documented pattern.

## 4. Queries (draft §4)

### 4.1 Declaration and iteration

```maple
query movable {           -- named query
	Position
	Velocity
}

local movableQuery = query { Position, Velocity }

for e, pos, vel in query { Position, Velocity } do   -- loop; no .iter()
	pos.x += vel.x * dt
end

for e, burn in Lobby query { Burning, !Dead } do     -- world-qualified: Round 1 = default world only (D020)
	burn.duration -= dt
	if burn.duration <= 0 then
		e.remove(Burning)
	end
end
```

### 4.2 Term kinds (draft §4.2; O-14a — the draft's markers are authoritative)

| kind | symbol | keywords | example |
|---|---|---|---|
| required (read+write) | *(none)* | — | `Position` |
| read-only | `-` | `read`, `const` | `-Velocity` |
| without | `!` | `without` | `!Dead` |
| with (filter) | *(none)*, `&` | `with` | `Enemy`, `&Enemy` |
| optional | `?`, `+` | — | `?Shield`, `+Shield` |

```maple
query combat {
	Position
	-Velocity      -- read Velocity / const Velocity
	!Dead          -- without Dead
	&Enemy         -- Enemy / with Enemy
	+Shield        -- optional (v1's `+` = positive alias is wrong; O-14a)
}
```

**Lexing rule inside a query body (O-04 applied to `do … end` style):** there are **no
binary operators** in a query body. `- ! & ? +` are **prefix** operators of the following
term only. A new term may start at a line start (after a newline) or after a `,` on a
one-line body; therefore `Position` newline `-Velocity` is **two terms**, never
`Position - Velocity`. One-line bodies separate items with `,` (§1.3); multi-line bodies
separate by line break (commas optional).

**What jecs does not have (Q4, verified):** no optional term, no read-only modifier —
`:with`/`:without` only. So read-only is a **compile-time** concept (writes back to that
binding are `MAPLE0504`-class errors), and optional terms compile to a separate read of
that component (may be `nil`); the query itself does not filter on them. Change detection
(`#Position`) and Any-Of (`A | B`) are cut (draft §4.2 note) — they cannot map to jecs
without overhead.

### 4.3 Caching (draft §4.3; Q3)

```maple
@cached query movable {
	Position
	Velocity
}

local movableQuery = @cached query { Position, Velocity }
```

`@cached` (before `query`, both positions) compiles to `:cached()` — exists (Q3),
auto-invalidates on archetype create/delete, errors only for a query with no positive/with
term (C3). Cached queries are re-iterable (Q14).

### 4.4 Loop bindings (O-21; run-verified, D035)

After `e`, a `for` loop binds one variable per query term **that carries data**, in the
order the terms are written. What each term contributes:

| term | variable | where the value comes from |
|---|---|---|
| required value component (`Position`) | yes — the value | iteration slot |
| read-only (`-Velocity` / `read Velocity` / `const Velocity`) | yes — the value; writing back is `MAPLE0504` | iteration slot |
| optional (`?Shield` / `+Shield`) | yes — may be `nil` | separate `world:get(e, Shield)` after the loop opens (D011 — the term is **not** part of the query) |
| wildcard pair, **valued** relation (`DealsDamage(_)`) | yes — the pair's value | iteration slot |
| wildcard pair, **unvalued** relation (`Targeting(_)`) | yes — the target entity | `world:target(e, Targeting)` inside the loop (C14) |
| pair with a given target (`ChildOf(player)`) | none — filter | — |
| tag (`Hostile`) | none — filter | — |
| `with` / `&`, `without` / `!` | none — modifiers | — |

**Positional slots and `_` padding:** every query term occupies exactly one positional
slot in jecs iteration, carrying the term's stored value or `nil` (run evidence:
`maple/spike/r1_o21_bindings.luau`, pinned by `maple/codegen/query-bindings.test.luau`
in the gate). Terms with no variable still take their place, so codegen emits `_` for
an unbound term that precedes a bound one — `for e, _, pos in world:query(Hostile,
Position)` — and may omit trailing unbound slots. Variables sourced from `get`/`target`
are locals declared immediately after the loop opens (packed per `CODEGEN_NOTES.md`).

**Known limit:** for a valued wildcard relation the single variable is the *value*, so
one loop cannot also bind that pair's target (BACKLOG: expose `world:target` syntax).

## 5. Relationships in code (draft §5 usage)

```maple
entity sword {
	ChildOf(player)
	DealsDamage(slime) = 25
}

e.add(Targeting(boss))
e.remove(Targeting(boss))

for e, target in query { Targeting(_) } do   -- `_` = wildcard target (jecs.w)
end

for e, pos in query { ChildOf(player), Position } do
end
```

- `Relation(target)` in an entity body, `e.add`/`e.remove`, and query terms all build
  `jecs.pair(Relation, target)` (Q6); `_` maps to `jecs.w`.
- `Rel(target) = value` stores the relation's value (§2.4).
- Deleting a target follows jecs defaults (Q6/Q7) — documented, no attribute (O-14d).

## 6. Systems, phases and the `@schedule` file (draft §6; O-05, Q15)

### 6.1 Handlers (draft §6.1) — Luau `on … end`, no braces, no `system` wrapper

```maple
local function movementSystem(dt: number)
	for e, pos, vel in query { Position, Velocity } do
		pos.x += vel.x * dt
	end
end

on Update(dt: number)          -- a frame phase: MUST be declared in @schedule
	movementSystem(dt)
end

on Input(dt: number)
end

on PreStartup() end            -- built-in startup hooks (the ONLY built-ins: O-05)
on Startup() end
on PostStartup() end
on Ready() end
```

- **Phase names have no built-ins** beyond the four startup hooks (O-05). `Input`,
  `Update`, … in examples are user names and must be declared in `@schedule`;
  `on <Phase>` for an undeclared phase is `MAPLE0501`.
- **Order inside one phase is not a feature (O-05):** same phase, same file or across
  files — the language promises nothing. The implementation still sorts reproducibly
  (D009: `(file path, line)`) so bugs reproduce; docs say not to rely on it. No read/write
  conflict check exists (O-05; a future one goes to `BACKLOG.md`).

**Disambiguation of `on` (grammar §17):** after `on`, an identifier from
`{add, change, remove}` followed by another identifier is a component hook; `construct`/
`destroy` followed by `Entity` is a lifecycle hook; `enable`/`disable` followed by an
identifier is a phase-state hook; anything else is a phase handler. So a phase named
`enable` still works: `on enable(dt)` is a phase handler.

### 6.2 The `@schedule` file (draft §6.2)

Exactly one file per project, no other syntax inside:

```maple
@schedule -- this file is the schedule file; nothing else may appear in it

schedule Heartbeat {
	Input
	PreUpdate
	Update
	PostUpdate
	FixedUpdate { dt = 1/60 }   -- fixed timestep: accumulator, capped catch-up
	Cleanup
}

schedule RenderStepped {
	Camera
	UI
}

PreStartup {                    -- startup file order, top-down (file stems, D028)
	file_name
	file2_name
}
```

- **Phase declaration:** `schedule <Event> { <phases top-down> }` declares the phases of
  that RunService event and orders them (**listed order = phase order** — the only order
  the language promises, O-05). The same phase name may appear under only one event
  (`MAPLE0506`).
- **Coverage (O-08, Q15):** every usable RunService event must be nameable — the eight of
  Q15c: `Heartbeat`, `PostSimulation`, `PreAnimation`, `PreSimulation`, `Stepped`,
  `PreRender`, `RenderStepped`, `Rollback`. `Misprediction` and `RobloxGuiFocusedChanged`
  are `MAPLE0507` (connect fails / security, Q15c). **Sides (per handler file, D025):**
  `PreRender`/`RenderStepped` are client-only — a handler for their phases in an `@server`
  file is `MAPLE0502`; the rest are both sides; `Rollback` is usable on both **with a
  warning** that it was never observed firing (O-14c, D006).
- **Handler arguments** follow the official parameter lists (Q15b): `Heartbeat(dt)`,
  `Stepped(time, dt)`, etc.; omitting them is fine.
- **Home schedule:** the **first** `schedule` statement in the file is the home schedule —
  event buffers rotate at its tick end (O-08, §8.3).
- **Startup file lists (draft):** `PreStartup { … }` (and `Startup`/`PostStartup`/`Ready`)
  list file **stems** top-down; the generated bootstrap requires them in that order before
  running the phase. Duplicate stems in one list are `MAPLE0513` (D028). (v1's
  index-discovered file list is dropped — `SPEC_REBASE.md` row 6.2.4.)
- **Runtime enable/disable (draft statements):**

```maple
enable Input
disable Input
```

  compile to the scheduler's phase switch (generated API underneath; M4 runtime
  `enable`/`disable`). Disabled phases skip their handlers; the event still ticks (buffer
  rotation depends on home-schedule ticks, O-08). `FixedUpdate { dt = … }` sets a fixed
  timestep for that phase: accumulator with a **cap on catch-up steps** — excess time is
  dropped after the cap with a debug warning (v1 semantics kept, `SPEC_REBASE.md` row
  6.2.5).

## 7. Lifecycle, observability, events and signals (draft §7)

### 7.1 Component, entity and phase hooks (draft §7.1)

```maple
on add Health(e, hp)
	print(e, hp)
end

on remove Health(e)
end

on change Health(e, new)       -- (e, new): jecs delivers no old value (Q5, D021)
end

on construct Entity(e)         -- scope: D022
end

on destroy Entity(e)           -- scope: D022
end

on enable Input()
end

on disable Input()
end
```

- **Several hooks per component are allowed (O-14f):** they compile to jecs' multi-listener
  signals (`world:added` / `world:removed` / `world:changed` — Q5; `world:changed` also
  wires listeners registered after the component already has values, M3 run evidence, C25).
  v1's "duplicate hook" error is gone (N6 resolved by O-14f).
- `on change` fires **only on `set`**, never on in-place table writes (Q5, §3).
- **No `old` parameter (D021):** jecs hooks deliver the new value only (Q5). Signature is
  `(e, new)`; more parameters are `MAPLE0512`. The draft's own example with `(e, old, new)`
  is therefore rejected — listed in B2's example checklist; storing old values would tax
  every `set` (zero-overhead rule).
- **Lifecycle coverage (O-14e, D022):** `construct` fires for entities created by compiled
  `entity { … }` statements; `destroy` fires immediately before an explicit
  `e.despawn()` / `Main.despawn(e)`. Neither fires for hand-written `world:entity()`,
  cascade deletions (jecs cleanup, `ChildOf` children), nor direct `world:delete`. (v1's
  `on spawn`/`on despawn` names are dropped per O-14e.)
- **Phase-state hooks** `on enable/disable <Phase>()` run when the scheduler switches the
  phase (draft; maps to M4 scheduler callbacks).
- Hooks run **inside** world mutation: no structural changes (add/remove entity) in a hook
  body (Q5, `how_to/110`; D004 documents collect-then-apply).

### 7.2 `observe` (draft §7.2; Q9)

```maple
observe enter { Health, Poisoned, !Dead }(e, hp, poison)
	-- runs once when the entity first matches all terms
end

observe leave { Health, Poisoned, !Dead }(e)
	-- runs when any term stops matching
end
```

jecs has **no public multi-term observer** (Q9: `world.observer` nil, archetype events
internal to `:cached()`). Maple's runtime builds it: per-component `added`/`removed`
signals + a membership set seeded with entities that already match; transitions fire
enter/leave; deletion clears membership (Q9 conclusion, M4 prototype `maple/runtime/
observer.luau`). Hooks run inside world operations → observe bodies must not make
structural changes directly (defer, Q5).

### 7.3 Events and buffers (draft §7.3; O-08, O-14b)

```maple
event DamageDealt {
	attacker: EntityId,
	target: EntityId,
	amount: number,
}

emit DamageDealt { attacker = a, target = b, amount = 25 }   -- default world, no audience
Lobby.emit(DamageDealt { attacker = a, target = b, amount = 25 }) -- Round 1: default world only (D020)

on Update(dt: number)
	for ev in events DamageDealt do
		-- ev.attacker, ev.target, ev.amount (plain values, Q1)
	end
end
```

- Payloads are plain tables; `EntityId` fields are plain numbers (Q1). One-line bodies
  follow §1.3.
- **Buffers (O-08):** every event type lives in a double buffer that rotates at the end of
  the **home schedule** (§6.2); every `for ev in events X` site keeps its **own cursor**, so
  each reader sees each event exactly once even when schedules tick at different rates.
  Cost (owner-noted): one cursor variable per reader site; an event lives up to two home
  ticks.
- **`emit … to/except` exists only on `@remote` events (O-14b):** plain events have no
  audience (v1's `to all|server|client` on plain events is dropped, `SPEC_REBASE.md` row
  7.3.2).

### 7.4 Signals (draft §7.4; D024)

`signal` declarations provide immediate callbacks, **borrowed from Mint** (its
`runtime/Signal.luau` + vendored SignalPlus, I-06): `signal Name(params)` at top level;
`Name:Fire(...)` / `Name:Connect(fn)`. Round 0b specifies the surface only; the keyword is
implemented in Round 1 by copying Mint's proven module — decision D024 (alternative: drop
the keyword and use only `on change`/`observe`).

## 8. Roblox integration (draft §8.1–8.3)

### 8.1 `@linked` (draft §8.1)

```maple
@linked component Rig: Model
@linked component Part: BasePart
```

The attribute binds an entity component to a Roblox `Instance` of the given class, both
directions: despawning the entity calls `:Destroy()` on the Instance; destroying the
Instance despawns the entity. (v1's `@linked Part on p.Base` field-path form is dropped —
`SPEC_REBASE.md` row 8.1.1.)

### 8.2 `@collection` (draft §8.2; O-07, D010)

```maple
@collection tag KillBrick             -- Roblox tag name = "KillBrick"; also the Maple tag
@collection("EnemyNPC") tag Enemy     -- explicit Roblox tag name; Maple tag = Enemy
```

The identifier after `tag` **is the Maple tag component** as well (same-name rule,
`[designed here]` from O-18's "symmetric with add", D034): gaining the Roblox tag gives
the entity that component; losing it removes that component.

Wired at `Startup` via `GetInstanceAddedSignal` / `GetInstanceRemovedSignal`. When an
Instance gains the tag: **look up first whether an entity already exists for that Instance;
create only if not** (O-07), storing the Instance in the built-in component
**`InstanceRef`** (D010) and setting the same-named Maple tag component.

**Removal semantics (O-18, D034):**

- **Tag removed** (`RemoveTag`, instance still in the DataModel): the Maple tag
  component is **removed** from the entity — the entity survives (it keeps
  `InstanceRef`); a later re-tag reuses the same entity (O-07 lookup-or-create).
- **Instance destroyed**: the entity is **despawned**. Detection: the binding
  connects `Instance.Destroying` once per bound instance; the
  `GetInstanceRemovedSignal` callback checks `inst:IsDescendantOf(game)` and only
  removes the tag component on a genuine untag — on a DataModel exit it does
  nothing (the tag is still on the instance; `Destroying` handles destruction).
  Either callback order is tolerated.
- **Left the DataModel without `Destroy()`** (plain unparent): neither — the tag
  component stays (the instance is still tagged) and the entity is not despawned.

Evidence: official CollectionService docs fetched 2026-12-09
(`GetInstanceRemovedSignal` fires on `RemoveTag` **and** on DataModel exit;
`RemoveTag`/`Destroy` both fire it) and `Instance.Destroying` in the API dump
(`docs/MINT/spikes/analyze/globalTypes.d.luau:9451`) — C27/C28. Real Roblox
behaviour beyond the fake service is an owner check (C21, R1-02).

### 8.3 Services (draft §8.3)

```maple
service Players ReplicatedStorage     -- draft's whitespace form (D027)

service {
	Players,
	ReplicatedStorage,
}
```

Mint-style service statements (LANGUAGE.md:7 — Mint also accepts comma-separated
single-line lists; Maple accepts whitespace **and** commas, D027). Services are reached
through a `Services` seam like Mint's (audit §3) so Lune tests inject fakes. Packages:
plain Luau via Wally only (O-09).

## 9. Replication and remotes (draft §8.4–8.5; O-10, O-15) — design only

Full design in **`docs/maple/REPLICATION_DESIGN.md`** (fixed per O-15 in B4). Spec-level
rules:

```maple
@replicated component SecretRole: string                                            -- default: nobody sees it
@replicated(all) component Health: number
@replicated(all, unreliable) component Position { x: number, y: number, z: number }
@replicated(owner) component Inventory { items: { string } }

net.allow(e, player)
net.allow(e, { player1, player2 })
net.allow(e, SecretRole, { player1, player2 })
net.deny(e, player)

@remote(client -> server) event AttackRequest { target: EntityId }
@remote(server -> client) event PlayVfx { pos: Vector3, kind: string }

emit PlayVfx { pos = p, kind = "hit" }                        -- remote, all players
emit PlayVfx { pos = p, kind = "hit" } to player              -- one player
emit PlayVfx { pos = p, kind = "hit" } to { player1, player2 }
emit PlayVfx { pos = p, kind = "hit" } except attacker
```

- **Fail-closed default (O-15):** `@replicated` with no level sends to **nobody** until
  `net.allow` — per entity, optionally per component. On allow, the runtime sends an
  initial snapshot; on deny it sends despawn/hide so no ghosts remain. The Round 0
  project-file `net { allow, deny }` config is **dropped** (O-15).
- **`@remote` direction decides who may emit**; `to`/`except` audiences are Player-valued
  and exist **only** here (O-14b). Transport is not chosen (inputs §5): the interface in
  REPLICATION_DESIGN.md stays transport-agnostic.
- **Client-sent `EntityId` is never trusted (O-10):** generated receive code runs before
  user code and checks existence with generation-aware `contains` (Q7 — never `exists`);
  later phases add sender-visibility, using the checklist adapted from Mint's
  `docs/MINT/docs/REPLICATION.md` §8 (kept in REPLICATION_DESIGN.md).

## 10. Codegen surface (what the compiler emits)

- **Per source file:** a module holding its handlers; `on <Phase>` handlers are functions
  registered with the scheduler; `emit` writes into the double buffer; query loops compile
  to `world:query` loops with §4's rewrites; hooks compile to `world:added/removed/changed`.
- **Registry:** one generated file (merged `@world` + components + tags, §2.1) created
  before any world (Q8 order rule).
- **Entry points per side:** a generated bootstrap that (a) requires the registry, (b)
  requires the startup file lists of `PreStartup → Startup → PostStartup → Ready` in
  declared order (§6.2), (c) runs those phases once, (d) connects **one handler per usable
  RunService event** named in `@schedule` (one connection per event — Mint scheduler shape,
  Q15a), (e) installs event-buffer rotation at the home schedule's tick.
- **Line correspondence:** §1.4 (O-12) — the method and its limits are documented with
  Mint evidence in `CODEGEN_NOTES.md`.

## 11. Multi-world (deferred; draft §3, inputs §5)

**Status: deferred.** Round 1 runs a single default world. The syntax is kept free for
later rounds (inputs §5): `in <World>`, world-qualified queries/calls, `Lobby.emit(…)`.
Design notes carried forward from the draft: static world membership decided at creation;
an ID mapper only for entities in several worlds (single-world entities pay nothing);
cross-world calls go through the destination world. **Round-1 rule (D020):** only the
default world name compiles (`MAPLE0509` for anything else). Moving an entity between
worlds at runtime stays open (inputs §5).

## 12. Claims table (jecs / Roblox / Luau / Mint statements)

Tags: `verified (id)` = spike run or source line in `ROUND0_SPIKE.md`; `contradicted (id)` =
spike disproved it; `unverified` = nobody has checked.

| # | Claim | Tag |
|---|---|---|
| C1 | `EntityId` is a plain number (i53 = id + generation×mask) | **verified (Q1)** |
| C2 | Query iteration yields stored references for tables; scalars are values | **verified (Q2)** |
| C3 | `Query:cached()` exists; auto-invalidates via archetype observers; errors only with no positive/with term | **verified (Q3)** |
| C4 | Query modifiers are `with`/`without` only; no optional, no read-only | **verified (Q4)** |
| C5 | Hooks: raw `OnAdd/OnChange/OnRemove` one per component; signals `added/changed/removed` multi-listener; in-place mutation fires nothing | **verified (Q5)** |
| C6 | `pair`, wildcard `w`, `Exclusive`, `OnDelete/OnDeleteTarget`, `ChildOf` deletes children by default | **verified (Q6, Q7)** |
| C7 | Ids recycle with generations; `contains` is generation-aware, `exists` is not; stale `set` can alias the recycled entity | **verified (Q7)** |
| C8 | Component ids: first 256, creation order decides ids; same order ⇒ same ids across worlds | **verified (Q8)** |
| C9 | No public multi-term observer; archetype events are internal to cached queries | **verified (Q9)** |
| C10 | `set` stores by reference; `get` returns the same reference | **verified (Q10)** |
| C11 | Singleton pattern: `set(Comp, Comp, v)` / `get(Comp, Comp)`, per world | **verified (Q11)** |
| C12 | Removing the current entity's component inside its loop is safe; removing another entity's mid-loop is unsafe; no deferral | **verified (Q12)** |
| C13 | `--!strict` consumer code analyzes cleanly with luau-lsp 1.70.1 **iff** `LuauSolverV2=true`; 2 errors remain inside vendored jecs itself | **verified (Q13)** |
| C14 | `jecs.version` does not exist; version is `wally.toml` = 1.0.15, license file = MIT | **verified (Q14, B1)** |
| C15 | Official RunService has 9 events with the sides/args of the Q15b table | **verified (Q15b, fetched 2026-12-09)** |
| C16 | `Misprediction` cannot be connected from game code; `RobloxGuiFocusedChanged` is RobloxScriptSecurity; `Rollback` connects both sides, never observed firing | **verified (Q15c, Mint S03 Studio 0.745)** |
| C17 | `RenderStepped`/`Stepped` superseded (usable) by `PreRender`/`PreSimulation` | **verified (Q15b migration notes)** |
| C18 | Mint exposes 7 RunService events + side diagnostics; one connection per event; rank-then-name ordering | **verified (Q15a, file:line)** |
| C19 | jecs docs claim "ids must be registered in the same order in every world" (inputs §7) | **verified in effect (Q8 run)** |
| C20 | Wally package `ukendio/jecs` = 1.0.15, MIT (inputs §7 licence conflict resolved by the vendored `LICENSE`) | **verified (B1)** |
| C21 | CollectionService tag lookup-or-create semantics on real Roblox | **unverified** (fake service only; owner check R0-08) |
| C22 | Studio behaves like the Lune fake RunService for scheduling | **unverified** (owner; no Studio check this round) |
| C23 | Luau `type function` syntax is accepted by Roblox Studio's analyzer | **unverified** (only luau-lsp 1.70.1+V2, Q13) |
| C24 | `task.defer` availability/semantics used in hook guidance (`how_to/110`) | **unverified** here (quoted, not run) |
| C25 | `world:changed(Comp, fn)` wires listeners registered after the component has values; raw `world:set(Comp, jecs.OnChange, fn)` does not (fires only if registered before the component record exists) | **verified (M3 run, `_dbg_onchange`, recorded in D021-era SPEC §7.1 evidence)** |
| C26 | Mint side markers sit above `className`; `defaultSide = shared\|none` in `mint.config`; side diagnostics are `MINT0901`–`MINT0905` | **verified (source: `docs/MINT/docs/LANGUAGE.md:9-45`, `ERRORS.md:645-694`)** |
| C27 | `CollectionService:GetInstanceRemovedSignal(tag)` fires under two conditions: the tag is removed with `RemoveTag`, **or** an instance with the tag leaves the DataModel (destroy or unparent) | **verified (official docs fetched 2026-12-09: create.roblox.com CollectionService reference / Roblox/creator-docs `CollectionService.yaml`)** |
| C28 | `Instance.Destroying` exists and fires when the instance (or an ancestor) is destroyed with `Destroy()`; `SignalBehavior` chooses immediate vs deferred timing | **verified (API dump `docs/MINT/spikes/analyze/globalTypes.d.luau:9451` + official Instance docs fetched 2026-12-09)** |
| C29 | jecs iteration yields one positional slot per query term (value or `nil`, in written order); `with`/`without` add no slot; valued pairs (wildcard or given target) yield their value; `world:target(e, Rel)` returns the pair's target; `world:add` is idempotent while repeated `set` re-fires `changed` | **verified (run `maple/spike/r1_o21_bindings.luau` + `r1_o21_hooks_probe.luau`, 2026-12-09; asserted by `maple/codegen/query-bindings.test.luau`)** |

Contradictions found: the spike contradicted one first-pass reading — `world:exists` looked
like the existence API but is generation-blind (Q7), hence `contains` is mandated. Against
the draft: none contradicted; the draft's `on change (e, old, new)` example cannot be
honoured (Q5, D021 — listed in B2's example checklist).

## 13. Diagnostics (renumbered for the re-based constructs; `MAPLE####` per O-13)

| Code | Meaning | Level |
|---|---|---|
| `MAPLE0501` | undeclared phase in `on <Phase>` | error |
| `MAPLE0502` | event not usable / not available on this handler file's side | error |
| `MAPLE0503` | struct mismatch on named/annotated entity (O-01, D008) | error |
| `MAPLE0504` | assignment to a loop binding whose component type is unknown (or read-only term written back) — write `e.set(...)` | error |
| `MAPLE0505` | side marker misplaced or duplicated (D025) | error |
| `MAPLE0506` | phase declared under two events / redeclared | error |
| `MAPLE0507` | `Misprediction` / `RobloxGuiFocusedChanged` named in `schedule` | error |
| `MAPLE0508` | side marker on the `@world` or `@schedule` file (D025) | error |
| `MAPLE0509` | non-default world named — multi-world deferred (D020) | error |
| `MAPLE0510` | in-place table mutation while an `on change` hook exists for that component (D023) | warn |
| `MAPLE0511` | mutation of a non-current entity inside a query loop (syntactic best effort; Q12) | warn |
| `MAPLE0512` | `on change` handler must be `(e, new)` (D021) | error |
| `MAPLE0513` | duplicate file stem in a startup file list (D028) | error |
| `MAPLE0514` | `@replicated` / `@remote` / `@collection` / `@linked` applied to a non-component target | error |
| `MAPLE0515` | `Rollback` scheduled — never observed firing (D006) | warn |
| `MAPLE0103` | compiler edit changed the source line count — report this compiler bug (O-12, D040) | error |

(Renumbering vs v1: `MAPLE0505` changed meaning — duplicate hook removed per O-14f;
new codes 0508–0515 cover the re-based constructs. Final numbering is confirmed in
Round 1 against Mint's catalog patterns; the `MAPLE` prefix is O-13-fixed.)

## 14. Needs owner decision (genuine forks only; v1's N1–N6 are all resolved)

v1's N1 (`+` meaning) → O-14a (optional); N2 (audience vocabulary) → O-14b (`to/except`
on `@remote` only); N3 (`Rollback`) → O-14c (usable + warning); N4 (relation cleanup) →
O-14d (defaults); N5 (`on spawn` scope) → O-14e (`construct`/`destroy`, D022); N6
(duplicate hooks) → O-14f (allowed). What genuinely remains:

| # | Question | Options | Recommendation | Downside |
|---|---|---|---|---|
| N7 | Transport backend for `@remote`/`@replicated` (inputs §5, still open) | (a) Roblox native RemoteEvent first, (b) Blink, (c) ByteNetMax, (d) custom buffer | **(a)** ship the native backend first; the interface (REPLICATION_DESIGN §2) keeps (b)–(d) possible | later switch = new runtime, not new syntax |
| N8 | Which Mint lints to keep/adapt/drop (inputs §5) | (a) run Mint's full lint set with renames, (b) start from the diagnostics this spec needs only, (c) owner picks | **(b)** Round 1 implements the `MAPLE05xx` set above; the rest follow from Mint's catalog when the rename runs | some Mint lints arrive late |
| N9 | `signal` keyword timing (D024) | (a) implement in Round 1 with Mint's module, (b) defer until a consumer exists (BACKLOG) | **(a)** — the draft keeps it, the module exists and is proven | (b) keeps `vendor/signalplus` unused (I-06: may then be dropped) |

## 15. Owner-decision status (O-01..O-22, visible)

| id | subject | status in this spec |
|---|---|---|
| O-01 | struct by name, first-letter case-insensitive; annotation check | **applied** §2.3 (+D008) |
| O-02 | default world always the fallback | **applied** §1.2 |
| O-03 | `hp -= 1` ⇒ `set`; explicit `e.set` also | **applied** §3 |
| O-04 | comma rule for Maple braces; query prefix rule | **applied** §1.3, §4.2 |
| O-05 | no built-in phase names; no promised order in a phase | **applied** §6.1, §6.2 (+D009) |
| O-06 | `Main.resource` / `Main.get` | **applied** §2.2 (+D019) |
| O-07 | `@collection` lookup-or-create; built-in Instance component | **applied** §8.2 (+D010) |
| O-08 | event double buffer + cursors; `schedule` covers all usable events | **applied** §6.2, §7.3 |
| O-09 | plain Luau packages only | **applied** §0, §8.3 |
| O-10 | client-sent `EntityId` never trusted | **applied** §9 |
| O-11 | `.mple` extension | **applied** §0 |
| O-12 | line correspondence like Mint; declarations exempt, no shift | **applied** §1.4, §10 (method → CODEGEN_NOTES) |
| O-13 | rename names confirmed (`MAPLE####` etc.) | **applied** §13 header |
| O-14a–f | draft query markers; `to/except` remote-only; Rollback warn; no cleanup attr; construct/destroy hooks; multi-hooks | **applied** §4.2, §7.3, §6.2, §2.4, §7.1 (+D021/D022) |
| O-15 | replication: levels, runtime `net.allow/deny`, fail-closed, snapshot/cleanup | **applied** §9 (+REPLICATION_DESIGN B4) |
| O-16 | side markers Mint-style, default shared | **applied** §1.1 (+D025) |
| O-17 | jecs-dependent details decided by run, logged | **applied** throughout (D019–D028, D034–D035) |
| O-18 | `@collection` removal: untag removes the Maple tag, destroy despawns (agent decides detection) | **applied** §8.2 (+D034: `Destroying` + `IsDescendantOf`; claims C27/C28) |
| O-19 | `docs/MINT/` is a reference snapshot — copy, never edit in place; Maple gate is Maple-only with opt-in `check-mint.sh`; copied-code tests join the Maple gate | **applied** `scripts/check-all.sh` (Mint call removed) + `scripts/check-mint.sh` (R1-M0(a)); no `docs/MINT/` file touched in Round 1 so far (the two logged Round 0b edits stay) |
| O-20 | N7 transport: Roblox native first, interface transport-agnostic; N8: `MAPLE05xx` only + classified Mint-lint list in BACKLOG; N9: `signal` implemented in Round 1 from Mint's module | **applied** N7 → §9/REPLICATION_DESIGN (no transport code this round); N8 lint classification **owed in BACKLOG at M9**; N9 → M7 (D024) |
| O-21 | query loop binding rule (agent verifies against jecs and decides) | **applied** §4.4 (+D035, run-verified C29, gate test) |
| O-22 | owner tests once at the end of the round, including Studio; agent prepares an example project + exact Studio steps | **applied** M8 (`examples/` + `docs/maple/STUDIO_CHECK.md`) + owner checks R1-01…R1-05 |

## 16. Grammar sketch (EBNF-ish; covers every draft example)

```ebnf
File          = [ SideMarker ] FileBody ;
SideMarker    = "@server" | "@client" | "@shared" ;          (* first non-comment line; D025 *)
FileBody      = WorldFile | ScheduleFile | CodeFile ;
WorldFile     = "@world" { WorldDecl } ;                     (* nothing else allowed *)
WorldDecl     = "world" Ident [ "{" "default" "=" "true" "}" | "{" "default" "=" "true" "," "}" ] ;
ScheduleFile  = "@schedule" { ScheduleStmt } ;               (* nothing else allowed *)
ScheduleStmt  = "schedule" Ident "{" { PhaseName | FixedPhase } "}"
              | StartupPhase Ident "{" { FileStem } "}"
              | "enable" Ident | "disable" Ident ;
FixedPhase    = Ident "{" "dt" "=" Number "}" ;
StartupPhase  = "PreStartup" | "Startup" | "PostStartup" | "Ready" ;

(* ordinary code files *)
CodeFile      = { Decl | Stmt } ;
Decl          = ComponentDecl | TagDecl | ResourceDecl | StructDecl | RelationDecl
              | EventDecl | SignalDecl | QueryDecl | ServiceStmt | Attribute Decl ;
ComponentDecl = "component" Ident ( ObjectBody | ":" TypeName ) ;
TagDecl       = "tag" Ident ;
ResourceDecl  = "resource" Ident ( ObjectBody | ":" TypeName ) ;
StructDecl    = "struct" Ident ObjectBody ;                  (* bare component/tag names *)
RelationDecl  = [ "@exclusive" ] "relation" Ident [ ":" TypeName ] ;
EventDecl     = [ "@remote" "(" Direction ")" ] "event" Ident ObjectBody ;
Direction     = Ident "->" Ident ;                           (* client -> server | server -> client *)
SignalDecl    = "signal" Ident "(" [ Params ] ")" ;
QueryDecl     = [ "@cached" ] "query" Ident QueryBody ;
ServiceStmt   = "service" ( Ident { [ "," ] Ident } | ObjectBody ) ;   (* D027 *)

(* statements include Luau's, plus: *)
Stmt          = EntityStmt | EmitStmt | OnStmt | ObserveStmt | EnableStmt | ... ;
EntityStmt    = "entity" [ Ident ] [ "in" WorldList ] ObjectBody ;
WorldList     = Ident { "," Ident } ;
EmitStmt      = "emit" Ident ObjectBody [ "to" AudienceList ] [ "except" AudienceList ] ;
AudienceList  = Expr { "," Expr } ;                          (* Player or { Players }; @remote only, O-14b *)
OnStmt        = "on" HookHead "(" [ Params ] ")" Block "end" ;
HookHead      = ("add"|"change"|"remove") Ident             (* component hook: ident + ident *)
              | ("construct"|"destroy") "Entity"            (* lifecycle *)
              | ("enable"|"disable") Ident                  (* phase state *)
              | Ident ;                                     (* phase handler *)
ObserveStmt   = "observe" ("enter"|"leave") QueryBody "(" [ Params ] ")" Block "end" ;
EnableStmt    = ("enable"|"disable") Ident ;                (* also valid in @schedule *)

(* queries *)
QueryExpr     = [ Ident ] "query" [ Ident ] QueryBody       (* `Lobby query {…}` | `query name {…}` | `query {…}` *)
              | "@cached" [ Ident ] "query" [ Ident ] QueryBody ;
QueryBody     = "{" { [ "," ] Term } "}" ;                  (* §1.3 comma rule *)
Term          = [ PrefOp | PrefKw ] Ident ;
PrefOp        = "-" | "!" | "&" | "?" | "+" ;
PrefKw        = "read" | "const" | "without" | "with" ;      (* contextual: only inside a QueryBody *)
(* lexing rule (§4.2): inside QueryBody there are NO binary operators; Prefix binds only the
   following term; a term may start at a line start; one-line bodies separate with ",".
   Keyword prefixes are the draft's aliases (§4.2 table): read/const = "-", without = "!",
   with = "&". Outside a query body these words are ordinary identifiers. *)

ObjectBody    = "{" { [ "," ] BodyItem } "}" ;              (* §1.3 comma rule *)
BodyItem      = Ident "=" Expr | Ident | RelationCall | RelationAssign ;
RelationCall  = Ident "(" Expr ")" ;
RelationAssign= Ident "(" Expr ")" "=" Expr ;
```

**Example-coverage check (B2 acceptance):**

- All draft examples parse under this grammar **except one semantic class**:
  - `on change Health(e, old, new)` — parses, but **rejected by `MAPLE0512`** (D021: jecs
    delivers no old value, Q5; the draft itself flags this line as the agent's choice).
  - `entity shopkeeper in Lobby { … }`, `entity jack in Lobby, Main { … }`,
    `local npc = entity in Lobby { … }`, the whole §3 cross-world example, and
    `Lobby.emit(...)` — parse; Round 1 rejects non-default worlds with `MAPLE0509`
    (D020; deferred multi-world, inputs §5).
- Every other draft example (§2.1–§2.6, §4.1–§4.3, §5, §6.1–§6.2, §7.1–§7.3, §8.1–§8.5)
  parses as written, including `service Players ReplicatedStorage` (D027) and all
  one-line/multi-line comma-rule cases (§2.4 goblin/barrel/apple).
