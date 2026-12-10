# SPEC_REBASE.md — draft v2 vs SPEC v1, row by row (Round 0b B1)

**Method:** one row per construct of `SPEC_DRAFT_v2.md`, walked section by section, plus an
example-block checklist (Appendix). **Precedence (owner):** ROUND0_INPUTS decisions (O-01..O-17,
I-01..I-12) > spike facts (`ROUND0_SPIKE.md`, id in brackets) > draft v2 > anything else.
Where the draft contradicts a spike fact, the draft's intent is kept and changed only as far
as the fact forces — the row says so.

**v1 treatment** values: `same` (v1 already matched) / `different` (v1 said something else) /
`absent` (v1 did not cover it) / `invented` (v1 made it up against the draft).

**Resolution** values: `draft wins` / `spike wins (Qn)` / `owner (O-nn)` / `agent → B2` (new
decision, logged in DECISIONS.md when the re-base lands as D018+…) / `needs owner decision`.

---

## §1 Language foundation & compilation model

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 1.1 | Base language | Luau syntax + types as base, ECS/Roblox added | same (v1 §0/§1) | draft wins | — |
| 1.2 | Source & output | `.mple` → readable Luau ModuleScript, one entrypoint per side | same (I-04/I-05) | owner | I-04, I-05 |
| 1.3 | Zero-overhead rewrite | `e.set(...)` → `World:set(e, ...)` at compile; no handle objects | same (v1 §1 zero-overhead, Q1) | draft wins + spike (Q1: id is a plain number) | — |
| 1.4 | Default world rule | no `in <World>` ⇒ default world, **including when the compiler cannot tell which world `e` is in**; never an error | same (v1 §1.3 mapped O-02) | owner | O-02 |
| 1.5 | Inline & block attributes | every `@…` attribute writable inline or on its own line above | absent in v1 | draft wins | — |
| 1.6 | Comma rule | Maple braces: one line ⇒ commas required; multi-line ⇒ commas optional everywhere; Luau tables keep Luau rules | same intent (v1 §5) but v1's body list differed; draft explicitly includes `@world`, `@schedule` | owner | O-04 |
| 1.7 | Line correspondence | user-logic lines keep `.mple` line numbers; declarations exempt but must not shift later logic lines; method decided after studying Mint | different: v1 said "kept where cheap" (§11) | owner (supersedes v1) | O-12; method → B3(d) |
| 1.8 | Packages | plain Luau (Wally) packages only; no Maple-shipping libraries | same (O-09) | owner | O-09 |
| 1.9 | File sides | `@server` / `@client` / `@shared`; no marker ⇒ `@shared`; mirror Mint's placement/diagnostics; sides affect phases (§6.2) and one-sided services; agent decides how sides apply to the one `@world` / `@schedule` file | different: v1 §1.2 invented its own marker rules and side table | owner marker model + agent → B2 (world/schedule handling, Mint's rules checked first) | O-16; agent → B2 |

## §2.1 World declaration (`@world`)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.1.1 | `@world` file kind | exactly one file per project; **only** `world` statements allowed inside | same file kind (v1 §1.1); the "nothing else" restriction was implied, not stated | draft wins (explicit) | — |
| 2.1.2 | Example `world Main { default = true }` / `world Lobby` | several worlds in one file; `default = true` marks the main world; **first world is default** when none marked | different: v1 had default-world fallback (O-02) but no `default = true` attribute | draft wins; O-02 keeps the fallback | O-02 + draft |
| 2.1.3 | Registry compilation note | compiler merges `@world` + `component` + `tag` into one registry file so ids are stable and shared across worlds (same creation order in every world) | same (v1 §2.2 registry, Q8 run) | spike wins (Q8) — draft matches it | Q8 |
| 2.1.4 | Multi-world status | several worlds may be declared; **using** them is deferred (§3) | same (v1 §12 deferred) | owner (inputs §5: deferred) | inputs §5 |

## §2.2 Component, tag & resource

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.2.1 | `component Velocity { x: number, … }` and one-line `component Position { x: number, y: number, z: number }` | component with a record body (one-line ⇒ comma rule) | same style (v1 §2.2 `component Health { hp: number }`) | same | O-04 |
| 2.2.2 | `component Health: number` | scalar component shorthand (type after `:`) | absent in v1 (v1 only had record bodies) | draft wins | — |
| 2.2.3 | `tag Hostile` | tag = component with no data | same (v1 §2.2) | same | — |
| 2.2.4 | `resource GameClock { … }` | world-level singleton component | same (v1 §2.4, O-06, Q11) | owner | O-06 |
| 2.2.5 | Component = type | component/resource/tag names act as Luau types; may not collide with other type/global names | same (v1 §2.2, O-07 constraint) | owner constraint | O-07 |
| 2.2.6 | `Main.resource(GameClock, { … })` create; `Main.get(GameClock)` read | creation via `resource`, not `add`; read via `get` (nil if absent) | same (O-06; v1 §2.4) | owner | O-06 |
| 2.2.7 | Already-exists behaviour of `Main.resource` | draft silent | v1: debug assert + release no-op `[designed here]` | **agent → B2** (log; spike line in ROUND0_SPIKE Q11 points here) | D018 set |
| 2.2.8 | One-file recommendation; compiler merges anyway | components/tags may live anywhere; registry merges at compile | same (v1 §2.2) | same | — |

## §2.3 Entity template (`struct`)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.3.1 | `struct Slime { Position Velocity Health Hostile }` | struct = **template listing existing components/tags** (no field types) | different: v1 §2.1 struct = record of field types (`hp: number`) | draft wins (plan §1 names this difference; O-01's "compare by name against struct" only makes sense on the template reading) | O-01 + draft |
| 2.3.2 | Name-only matching | `entity slime { … }` checked against `struct Slime` ignoring first-letter case; anonymous `entity { … }` unchecked; `local e: Slime = entity { … }` = explicit check | same (v1 §2.5, D008) | owner + D008 | O-01, D008 |
| 2.3.3 | Missing/extra components vs template | incomplete or wrong-typed entity ⇒ compiler/LSP warning (allowed only if component carries its own struct) | same rules as v1 D008 | same | D008 |
| 2.3.4 | struct acts as a type; no separate file | `struct` usable like `type`; can sit in any `.mple` file | same (v1 §2.1) | same | — |

## §2.4 Entity creation & destruction

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.4.1 | `entity slime { Position = {…} Health = 200 Hostile }` | named entity spawns **immediately**, returns `EntityId`; body = component values / bare tags | same intent (v1 §2.5) | same | O-01 |
| 2.4.2 | `entity shopkeeper in Lobby { … }` | explicit world | different: v1 kept `in <World>` only as deferred syntax (§12) | draft wins syntactically; **Round 1 behaviour → agent B2** (see 3.1) | agent → B2 |
| 2.4.3 | `entity jack in Lobby, Main { … }` | static multi-world membership | absent (v1 had no multi-list form) | draft wins; usage deferred (§3) | inputs §5 |
| 2.4.4 | Comma examples: goblin one-line **with** commas; barrel one-line **without** ⇒ rejected; apple multi-line optional | O-04 applied to entity bodies | same rule (v1 §5) | owner | O-04 |
| 2.4.5 | `local bullet: EntityId = entity { … }`, `local npc = entity in Lobby { … }` | dynamic construction as an expression | same (v1 §2.5 dynamic forms; O-02 default world) | same | O-02 |
| 2.4.6 | `Main.despawn(bullet)` / `e.despawn()` | despawn via world or via entity (scope world, else default) | same (v1 §2.5 `e.despawn()`) | same | O-02 |

## §2.5 Component composition

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.5.1 | `e.set(Position, {…})`, `e.add(Hostile)`, `e.remove(Hostile)` | method forms rewrite to the entity's world, no overhead | same (v1 §2.5, Q10 reference semantics) | same | O-03 |
| 2.5.2 | `local pos = e.get(Position)` | read value (nil if absent) | same (v1 §2.5 `e.get`) | same | — |
| 2.5.3 | `local alive = e.has(Health)` | presence check | same (v1 §2.5 `e.has`; draft Appendix A #17 notes owner has not re-confirmed — kept, v1 already used it) | same (flag: appendix #17) | Appendix A #17 |
| 2.5.4 | `Main.set(e, Position, {…})`, `Main.add(e, Hostile)`, `Main.remove(e, Hostile)` | world-direct forms | same (v1 §2.5) | same | — |

## §2.6 Writing component values in a loop

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 2.6.1 | `hp -= 1` on non-table component ⇒ rewritten to `World:set(e, Health, hp-1)`; explicit `e.set` also fine | O-03 rewrite | same (O-03) | owner | O-03 |
| 2.6.2 | `pos.x += vel.x * dt` on table component ⇒ in-place field write | table components mutate in place | same (spike Q2: stored by reference) | spike (Q2) | — |
| 2.6.3 | in-place write does **not** fire `on change`; only `set` does; compiler should warn where detectable | warning is an agent detail | same fact (spike Q5); v1 documented it but had no warning plan | spike (Q5); **warning detail → agent B2** | agent → B2 |
| 2.6.4 | editing/deleting the iterated entity's own components is safe; mutating **other** entities mid-loop is unsafe | iteration-mutation rule | same (v1 D004, spike Q12) | spike (Q12) + D004 | D004 |

## §3 Multi-world & cross-world access (deferred)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 3.1 | Deferred status | design goal only; `in <World>` syntax kept; Round 1 = single default world | same (v1 §12) | owner (inputs §5: deferred) | inputs §5 |
| 3.2 | Static membership / ID mapping / cross-world calls + `Lobby query {…}` example | membership decided at creation; mapper only for multi-world entities; calls go through destination world | same design (v1 §12) | draft wins (kept for later rounds) | — |
| 3.3 | Round-1 meaning of `in <otherWorld>` | draft silent (defers use) | absent in v1 | **agent → B2**: accept `in <default>`, compile-error `MAPLE05xx multi-world deferred` for others (keeps syntax free per inputs §5) | agent → B2 |

## §4.1 Query declaration & iteration

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 4.1.1 | `query movable { Position Velocity }` (named, brace body) | named query declaration | different: v1 §4.1 used `query Health, Position` / `:with` chains | draft wins (O-14a context: markers/shape are the draft's) | draft |
| 4.1.2 | `local movableQuery = query { Position, Velocity }` | query value in a local | same idea (v1 `local q = query …`), different body syntax | draft wins (syntax) | — |
| 4.1.3 | `for e, pos, vel in query { Position, Velocity } do … end` | loop form, no `.iter()` | same idea (v1 §4.1), different term placement | draft wins (syntax) | — |
| 4.1.4 | `for e, burn in Lobby query { Burning, !Dead } do` | world-qualified query | absent in v1 (deferred multi-world only) | draft wins syntactically; Round 1: qualified world must be the default world (see 3.3) | agent → B2 |

## §4.2 Query expressions

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 4.1.5 | Operator table: required = plain; read-only = `-` / `read` / `const`; without = `!` / `without`; with = plain / `&` / `with`; optional = `?` / `+` | the five term kinds | **different — v1 had markers wrong** (v1: `-`/`!` = without, `&` = with, `?` = optional, `+` = positive) | owner O-14a: draft markers win | O-14a |
| 4.2.1 | `query combat { Position -Velocity !Dead &Enemy +Shield }` example | all five kinds in one body | n/a (v1 could not express this mix) | draft wins | O-14a |
| 4.2.2 | Term-reading rule | no binary operators inside a query body; `- ! & ? +` are prefixes; a term may start at a line start; single-line bodies use commas | same rule (v1 §4.2, O-04) | owner | O-04 |
| 4.2.3 | jecs gaps `[Q4]` | jecs has neither optional nor read-only ⇒ read-only is compile-time only (no writes back); optional compiles to a separate read (may be nil) | same (v1 §4.3, Q4 run) | spike (Q4) | — |
| 4.2.4 | Cut: change detection `#Position`, Any-Of `A \| B` | removed to map 1:1 onto jecs with no overhead | absent in v1 (v1 also did not have them) | draft wins (records the cut) | — |

## §4.3 Query caching

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 4.3.1 | `@cached query movable { … }` and `local q = @cached query { … }` | attribute before `query` ⇒ `:cached()` | different: v1 wrote `local q = query Health @cached { … }` (attribute after) | draft wins (placement) | spike (Q3: `:cached()` exists, auto-invalidates) |

## §5 Relationships

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 5.1 | `relation ChildOf` | plain relation declaration, no body | different: v1 `relation Likes` (same) but v1's exclusive form had a body `{ }` | draft wins | — |
| 5.2 | `@exclusive relation Targeting` | attribute **before** `relation`; replaces previous target automatically | different: v1 `relation Parent @exclusive { }` (attribute after name, braces) | draft wins; maps to `jecs.Exclusive` (Q6 run: second target replaces first) | O-14d area + Q6 |
| 5.3 | `relation DealsDamage: number` | relation carrying a value | absent in v1 | draft wins (pair value via `jecs.pair(Rel, target)` + set; value stored on the pair — implementation at Round 1; Q6 covers pairs) | draft + Q6 |
| 5.4 | Usage: `ChildOf(player)` in entity body; `DealsDamage(slime) = 25`; `e.add(Targeting(boss))` / `e.remove(...)` | function-call relation syntax | absent/different in v1 (v1 had no relation-call syntax in entity bodies) | draft wins | — |
| 5.5 | Query usage: `Targeting(_)`, `ChildOf(player)` | `_` = wildcard target | different: v1 §6 used `jecs.w` naming but no `_` sugar? (v1: `query { pair(Likes, _) }` in §4.2 example — actually v1 had `_` in its grammar §4.2 line 245: `for e in query { pair(Likes, _) }`) | draft wins (drops `pair()` wrapper: `Targeting(_)`) | spike (Q6: `jecs.pair`, wildcard `jecs.w`) |
| 5.6 | Cleanup | target deletion uses jecs defaults (Q6/Q7); **no cleanup attribute in Round 1** | different: v1 left a cleanup attribute as needs-owner-decision (§13) | owner O-14d: attribute dropped, defaults documented | O-14d |

## §6.1 Systems & phase hooks

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 6.1.1 | `local function movementSystem(dt) … end` + `on Update(dt: number) … end` | Luau functions; handlers are Luau `on Name(args) … end` blocks (no braces, no `system` wrapper) | different: v1 invented `system Ticker { on Update() { … } }` with brace bodies | draft wins (plan §1 names this; `system` wrapper dropped — enable/disable targets phases, draft §6.2) | draft |
| 6.1.2 | `on PreStartup() end` ×4 | only built-in names are the four startup hooks | same (O-05) | owner | O-05 |
| 6.1.3 | Phases must be declared in `@schedule`; no order promised inside a phase | `on <Phase>` undeclared ⇒ compile error | same (O-05, MAPLE05xx → renumbered in B2) | owner | O-05 |
| 6.1.4 | `on Input(dt: number) end` example | custom phase example (Input is NOT built-in) | same caveat in v1 | owner | O-05 |

## §6.2 Scheduling (`@schedule`)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 6.2.1 | One `@schedule` file, no other syntax | project-wide schedule file | same (v1 §1.1) | same | — |
| 6.2.2 | `schedule Heartbeat { Input PreUpdate Update PostUpdate FixedUpdate { dt = 1/60 } Cleanup }` | per-event `schedule <Event> { phases in order }` statements | different: v1 `on Heartbeat { Update Physics }` inside one big `@schedule { … }` block | draft wins (plan §1 names this) | O-05 (order between phases = the listed order) |
| 6.2.3 | `schedule RenderStepped { Camera UI }` example | second event block | different (v1 same idea, different form) | draft wins | — |
| 6.2.4 | `PreStartup { file_name file2_name }` | startup **file order** per phase, listed top-down | different: v1 discovered the file list from the project index `[designed here]` | draft wins (explicit list) | draft; discovery dropped |
| 6.2.5 | `FixedUpdate { dt = 1/60 }` inside a schedule | fixed timestep declared in the schedule file | different: v1 exposed `Main.schedule.setFixed(...)` as runtime API only | draft wins (declaration in file); runtime enable/disable stays (6.2.9) | draft; cap semantics keep v1/D-schedule design (cap + drop backlog) |
| 6.2.6 | Coverage: every usable RunService event nameable; side rule per handler file; unusable events = compile error; `Rollback` usable **with warning** | Q15 table is the source; `Misprediction`, `RobloxGuiFocusedChanged` = errors | same (v1 §7.2; D006) | owner O-14c + spike Q15 | O-14c, D006, Q15 |
| 6.2.7 | Home schedule = first `schedule` statement in the file | buffer rotation point | different wording (v1: first `on <Event>` block); same meaning | owner O-08, draft form | O-08 |
| 6.2.8 | `enable Input` / `disable Input` statements (runtime) | phases switchable at runtime | different: v1 had `Main.schedule.enable("Update")` API, no language statements | draft wins (statements; generated API underneath) | draft |
| 6.2.9 | Example block `schedule Heartbeat {…}` + `PreStartup {…}` | — | — | covered by 6.2.2–6.2.4 | — |

## §7.1 Component, entity & phase hooks

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 7.1.1 | `on add Health(e, hp) … end`, `on remove Health(e) … end`, `on change Health(e, old, new) … end` | Luau-style hook blocks | different: v1 `on add Health(e, v) { … }` (braces) | draft wins (block style) | draft |
| 7.1.2 | Multiple hooks per component allowed | several `on add Health` compile to multi-listener signals | **different: v1 made a second hook a compile error** (MAPLE05xx duplicate hook, N6) | owner O-14f: error removed; multi-listener is real (`world:changed` multi-listener + `world:added`, spike Q5) | O-14f, Q5 |
| 7.1.3 | `on change` fires only on `set`, never on in-place table writes | — | same (Q5) | spike (Q5) | — |
| 7.1.4 | `old` parameter in `on change` | draft notes jecs hooks carry **no old value** `[spike Q5]`; agent chooses: drop `old` or store it | absent in v1 (v1 also had no `old`) | **agent → B2**: drop `old` (signature `(e, new)`); storing old would add a write-path cost on every `set`, contradicting zero-overhead (1.3); alternative logged | agent → B2 |
| 7.1.5 | `on construct Entity(e)` / `on destroy Entity(e)` | entity lifecycle hooks; coverage limited by what jecs offers; agent defines it | different: v1 invented `on spawn` / `on despawn` (O-14e drops them) | owner O-14e; **coverage → agent B2** (see decision) | O-14e, Q7/Q9; agent → B2 |
| 7.1.6 | `on enable Input()` / `on disable Input()` | phase state hooks | absent in v1 | draft wins; implementation = scheduler enable/disable callbacks (runtime has enable/disable, M4) | draft |
| 7.1.7 | Hooks run inside world mutation ⇒ no structural changes in a hook body | documented rule | same (Q5, D004) | spike (Q5) | D004 |

## §7.2 Observe

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 7.2.1 | `observe enter { Health, Poisoned, !Dead }(e, hp, poison) … end` / `observe leave { … }(e) … end` | enter/leave over a query; Maple runtime provides it (jecs has none) | different: v1 `observe { … } { on enter(e,…) {…} on leave(e){…} }` double-brace form | draft wins (form); implementation basis unchanged (Q9: membership set + added/removed signals, prototype in M4) | O-14e area + Q9 |
| 7.2.2 | Parameter binding `(e, hp, poison)` | bound values of the query terms | v1 same idea | same | Q9 |

## §7.3 Events (buffered)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 7.3.1 | `event DamageDealt { attacker: EntityId, target: EntityId, amount: number }` | event declaration; entity fields typed `EntityId` | different: v1 used `source: entity` as type name | draft wins (`EntityId`; Q1: ids are plain numbers) | Q1 |
| 7.3.2 | `emit DamageDealt { … }` / `Lobby.emit(DamageDealt { … })` | plain emit has **no audience** (world-scoped default world; `Lobby.emit` form) | **invented in v1**: `emit … to all\|server\|client\|query` | owner O-14b: audiences only on `@remote` events | O-14b |
| 7.3.3 | `for ev in events DamageDealt do … end` (inside `on Update(dt)`) | read loop with per-site cursor | same (v1 §8) | owner | O-08 |
| 7.3.4 | Double buffer, rotates at home schedule; cursor per read site; two-tick lifetime | — | same (O-08) | owner | O-08 |
| 7.3.5 | `emit … to/except` only on `@remote` events | plain events have no receivers | different (v1 gave plain events audiences) | owner O-14b | O-14b |

## §7.4 Signals (immediate)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 7.4.1 | Borrow Mint's `signal` system directly for immediate callbacks | `signal` keyword/feature reused from Mint | absent in v1 (Round 0 cut SignalPlus integration) | draft wins; implementation choice (reuse Mint runtime module vs vendor/signalplus) → B2/B3, I-06 keeps vendors only if used | draft + I-06; agent → B2 |

## §8.1 Instance references (`@linked`)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 8.1.1 | `@linked component Rig: Model` / `@linked component Part: BasePart` | attribute on a **component** typed by Roblox class; two-way lifecycle (entity despawn ⇒ `:Destroy()`, Instance destroyed ⇒ despawn) | **invented in v1**: `@linked Part on p.Base` (bind an instance reachable from an entity field) | draft wins (plan §1 names the difference); v1's field-path binding dropped | draft; O-07 area |
| 8.1.2 | Lifecycle direction | both directions, automatic | v1 only documented despawn→? (absent) | draft wins | — |

## §8.2 CollectionService tags (`@collection`)

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 8.2.1 | `@collection tag KillBrick` | tag name = Roblox tag name | different: v1 `@collection tag X on Workspace` (service path) | draft wins (plan §1: `on ServicePath` was v1's invention; dropped) | draft |
| 8.2.2 | `@collection("EnemyNPC") tag Enemy` | explicit Roblox tag name override | absent in v1 | draft wins | — |
| 8.2.3 | Bound at `Startup` via `GetInstanceAddedSignal` / `GetInstanceRemovedSignal` | wiring timing + API | same shape as v1 runtime (bindTag at build; M4 tested the signal names as fixture) | draft wins (timing = Startup phase) | O-07 |
| 8.2.4 | Lookup-or-create on tag add; Instance stored in built-in `InstanceRef` | — | same (O-07, D010) | owner + D010 | O-07, D010 |

## §8.3 Services & packages

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 8.3.1 | `service Players ReplicatedStorage` and `service { Players, ReplicatedStorage }` | Mint-style service statements (single line / brace list) | absent in v1 (v1 only had a `Services` seam in codegen §10) | draft wins; mirrors Mint (checked in B2 against Mint's own `service` syntax) | draft; I-06/audit §3 |
| 8.3.2 | Packages: plain Luau via Wally only | — | same (O-09) | owner | O-09 |

## §8.4 Component replication & runtime network filter

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 8.4.1 | `@replicated component SecretRole: string` (no level) | **default: sent to nobody** until `net.allow` | different: v1 §13 had a minimal `@replicated` sketch with no levels | owner O-15: fail-closed default | O-15 |
| 8.4.2 | `@replicated(all)`, `@replicated(all, unreliable)`, `@replicated(owner)` | levels + unreliable option as written | absent in v1 | owner O-15 (draft §8.4) | O-15 |
| 8.4.3 | `net.allow(e, player)` / `(e, {players})` / `(e, SecretRole, {players})`; `net.deny(...)` | **runtime** per-entity, per-component visibility | **invented in v1**: project-file `net { allow, deny }` config | owner O-15: config dropped, runtime model wins | O-15 |
| 8.4.4 | Snapshot on allow; despawn/hide on deny (no ghosts) | automatic initial snapshot + cleanup | v1 had generic snapshot/cleanup design | owner O-15 (draft semantics) | O-15 |
| 8.4.5 | Status: design only; transport undecided | — | same (inputs §5) | owner | inputs §5 |

## §8.5 Remote events

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 8.5.1 | `@remote(client -> server) event AttackRequest { target: EntityId }` / `@remote(server -> client) event PlayVfx { … }` | direction attribute on `event` | different: v1 mentioned `@remote(client -> server)` only in §13 prose; no syntax | draft wins (syntax) | O-10 |
| 8.5.2 | `emit PlayVfx { … }` / `… to player` / `… to { p1, p2 }` / `… except attacker` | audience = Player / Player list / except — **only on `@remote` events** | **invented in v1**: `to all\|server\|client\|query` on plain events | owner O-14b (draft form wins) | O-14b |
| 8.5.3 | Transport agnostic | syntax separated from transport (RemoteEvent / Blink / ByteNetMax / buffer) | same (inputs §5 open) | owner | inputs §5 |
| 8.5.4 | Client-sent `EntityId` never trusted; generated receive code checks existence with generation-aware detection before user code; later sender-visibility; checklist adapted from Mint `REPLICATION.md` | O-10 | same intent (v1 §13) | owner | O-10, Q7 |

## §9 Borrowed from Mint & open topics

| # | Draft construct | Draft (short) | v1 treatment | Resolution | Decision |
|---|---|---|---|---|---|
| 9.1 | Toolchain & CLI, type checking via luau-lsp + sourcemap, diagnostics/lints, Rojo/Wally, LSP/tree-sitter/Zed, Lune harness | reuse Mint's surrounding tools | same (audit; v1 §9/§11) | draft wins | audit |
| 9.2 | Language features borrowed: `service`, `signal`, typed remotes (no Maple packages) | — | partially in v1 (services seam; no `signal` keyword) | draft wins (see 7.4, 8.3) | — |
| 9.3 | Open: transport backend; dynamic world move; which Mint lints; real multi-world | kept open | same (inputs §5) | owner | inputs §5 |
| 9.4 | Open: `Shutdown` phase (server, `BindToClose`) — agent decides whether to add, with reason | draft leaves it to the agent | absent in v1 | **agent → B2**: recommend adding it as a fifth built-in startup hook bound to `BindToClose` on the server (Mint has it; cheap; O-05's "only names Maple provides" list grows by one) — decision logged at B2, flagged **changes the built-in hook set** | agent → B2 |

---

## Appendix — every draft example block and the row(s) covering it

| Draft location | Block contents | Rows |
|---|---|---|
| §1 | (no code block) | — |
| §2.1 | `@world` + `world Main { default = true }` + `world Lobby` | 2.1.1–2.1.2 |
| §2.2 | `component Velocity {…}`, `component Position {…}`, `component Health: number`, `tag Hostile` | 2.2.1–2.2.3 |
| §2.2 | `resource GameClock {…}` + `Main.resource(...)` / `Main.get(...)` | 2.2.4, 2.2.6–2.2.7 |
| §2.3 | `struct Slime { Position Velocity Health Hostile }` | 2.3.1–2.3.4 |
| §2.4 | create default world / `in Lobby` / `in Lobby, Main` | 2.4.1–2.4.3 |
| §2.4 | comma examples (goblin / barrel / apple) | 2.4.4 |
| §2.4 | dynamic `local bullet: EntityId = entity {…}`, `local npc = entity in Lobby {…}` | 2.4.5 |
| §2.4 | `Main.despawn(bullet)`, `e.despawn()` | 2.4.6 |
| §2.5 | `e.set/add/remove/get/has`, `Main.set/add/remove` | 2.5.1–2.5.4 |
| §2.6 | `hp -= 1` rewrite; `pos.x += vel.x * dt` in-place | 2.6.1–2.6.4 |
| §3 | `Lobby query {…}` cross-world loop, `Lobby.get(GameClock)` | 3.1–3.3, 4.1.4 |
| §4.1 | named `query movable {…}` | 4.1.1 |
| §4.1 | `local movableQuery = query { Position, Velocity }` | 4.1.2 |
| §4.1 | loop `for e, pos, vel in query {…} do` | 4.1.3 |
| §4.1 | `for e, burn in Lobby query { Burning, !Dead } do` + `e.remove(Burning)` | 4.1.4, 4.2.3 |
| §4.2 | `query combat { Position -Velocity !Dead &Enemy +Shield }` | 4.2.1–4.2.2 |
| §4.3 | `@cached query movable {…}`; `local movableQuery = @cached query {…}` | 4.3.1 |
| §5 | `relation ChildOf` / `@exclusive relation Targeting` / `relation DealsDamage: number` | 5.1–5.3 |
| §5 | entity body `ChildOf(player)`, `DealsDamage(slime) = 25`; `e.add(Targeting(boss))`, `e.remove` | 5.4 |
| §5 | queries `Targeting(_)`, `ChildOf(player)` | 5.5–5.6 |
| §6.1 | `local function movementSystem…`; `on Update(dt: number) … end`; `on Input`; four `on …Startup` one-liners | 6.1.1–6.1.4 |
| §6.2 | `@schedule` + `schedule Heartbeat {…FixedUpdate { dt = 1/60 }…}` + `schedule RenderStepped {…}` + `PreStartup { file… }` | 6.2.1–6.2.5, 6.2.9 |
| §6.2 | `enable Input` / `disable Input` | 6.2.8 |
| §7.1 | `on add/change/remove Health(…)` | 7.1.1–7.1.4 |
| §7.1 | `on construct Entity(e)` / `on destroy Entity(e)` | 7.1.5 |
| §7.1 | `on enable Input()` / `on disable Input()` | 7.1.6 |
| §7.2 | `observe enter {…}(e, hp, poison)` / `observe leave {…}(e)` | 7.2.1–7.2.2 |
| §7.3 | `event DamageDealt {…}`; `emit …`; `Lobby.emit(…)`; `for ev in events DamageDealt do` | 7.3.1–7.3.5 |
| §7.4 | (prose: borrow Mint `signal`) | 7.4.1 |
| §8.1 | `@linked component Rig: Model` / `Part: BasePart` | 8.1.1–8.1.2 |
| §8.2 | `@collection tag KillBrick` / `@collection("EnemyNPC") tag Enemy` | 8.2.1–8.2.4 |
| §8.3 | `service Players ReplicatedStorage` / `service {…}` | 8.3.1–8.3.2 |
| §8.4 | four `@replicated…` declarations; `net.allow/deny` forms | 8.4.1–8.4.5 |
| §8.5 | two `@remote(…) event …`; four `emit … to/except …` forms | 8.5.1–8.5.4 |
| §9 | (prose lists) | 9.1–9.4 |

**Rows without a resolution: none.** Rows resolving to `agent → B2` are decided and logged
in `DECISIONS.md` when the re-base lands (D018 = "spec re-based on the real draft" plus the
individual entries that follow it).
