# Maple specification (working spec, Round 0 M2)

**Status:** working draft for owner review (R0-03). Built from `docs/maple/ROUND0_PLAN.md`, `docs/maple/ROUND0_INPUTS.md` (owner decisions O-01…O-11 win) and the spike results in `docs/maple/ROUND0_SPIKE.md` (finding ids `Q1`–`Q15`, `A1`–`A7`, `B1`–`B3`).

> **Provenance note (read first).** The plan's read-first list names `docs/maple/SPEC_DRAFT_v1.md`; that file **does not exist anywhere in this repository** (searched with `find` and `git ls-tree -r HEAD` before any work; recorded in `PROGRESS.md`). This spec is therefore *not* a rewrite of the draft: it is a reconstruction of the language from the plan, the inputs and the spike. Every construct that neither the plan nor the inputs pins down is marked **[designed here]** and is subject to owner review; the acceptance line "`git diff` of `SPEC_DRAFT_v1.md` is empty" is vacuous (the file is absent and was never created or edited by the agent). Where this spec and any future recovered draft disagree, the owner decisions in `ROUND0_INPUTS.md` and the spike results win.

**Round 0 does not write the compiler.** This spec is the contract Round 1 implements.

---

## 0. Ground rules this spec depends on

- Output is readable Luau; Maple is a source-to-source compiler (I-05). Source extension `.mple` (I-04, O-11).
- Runtime ECS is the vendored **jecs 1.0.15** (I-03, B1). Every jecs claim below carries a spike finding id or is marked `unverified`.
- Only **plain Luau packages** are supported (O-09): no Maple-style libraries that ship `.mple` files; the one-registry-per-project rule needs no package story.
- Phases have **no built-in names** beyond the startup hooks; every frame phase must be declared in `@schedule` (O-05). Order inside one phase is **not promised** (O-05).
- `schedule` must be able to name **every usable RunService event** (O-08 owner addition; Q15c table).
- Multi-world (`in <World>`) is **deferred**; the syntax keeps it free (inputs §5).

---

## 1. Files and programs

### 1.1 File kinds

A Maple project is a tree of `.mple` files (plus plain Luau packages, §10). Each file has exactly one **kind**, decided by its first non-comment, non-blank line:

| Kind | Header | Contains |
|---|---|---|
| **world file** | `@world` | world declaration(s) [designed here] |
| **schedule file** | `@schedule` | phase and schedule declarations (exactly one per project in Round 1; more later — §12) |
| **source file** | *(none of the above)* | structs, components, tags, relations, resources, entities, queries, events, systems, handlers, functions |

EBNF:

```ebnf
File        = [ CommentOrBlank ] , FileKind , { Statement } ;
FileKind    = "@world" | "@schedule" ;
CommentOrBlank = "--" ... NEWLINE | NEWLINE ;
```

### 1.2 Sides

Every file has a **side**: `@server`, `@client`, or neither (= shared, runs in both VMs). The side is written as an own-line or inline attribute immediately after the file kind (or at the top of a source file):

```mple
@server
-- or inline:  @client @schedule { ... }   (side attribute before the kind)
```

**[designed here]** (the plan requires side-sensitive diagnostics — "a phase on an event that does not exist on the file's side is a compile-time diagnostic" — but the draft that would have defined the spelling is absent). Side rules:

- A handler `on <Event…>` in a file whose side does not include the event's side → compile error `MAPLE05xx event not available on this side` (sides per Q15c).
- `@server`-only services (per `data/sides.json`) used from a client file → Mint's existing side diagnostics pattern applies (Mint `MINT0901`/`MINT0902` are the model; codes become MAPLE* after the rename).
- Shared files compile into both sides; their handlers run in each VM.

### 1.3 World files and the default world (O-02)

```mple
@world
name Game          -- optional; names the default world
```

- There is exactly one **default world** in Round 1. Its generated registry lives in the generated registry module (§11).
- **O-02 (owner):** if no world is named — or the world of an expression cannot be determined from scope (e.g. `e` is a function parameter) — **the default world is always the fallback**. There is no diagnostic for "world unknown"; there is only an optional diagnostic when an explicit `in <World>` names an undeclared world (§12).
- Multi-world is deferred (§12); `in <World>` parses everywhere the grammar below marks `[in]` but is ignored (with no semantic effect) in Round 1.

---

## 2. Declarations

### 2.1 Structs (value shapes)

```mple
struct Slime {
    hp: number
    speed: number
}
```

- A struct is a compile-time record shape: it types components, entity bodies and (per O-01) checks named entities.
- One-line form uses the comma rule (§5): `struct V { x: number, y: number }`.

### 2.2 Components and tags

```mple
component Health { hp: number }      -- value component; struct-backed
component Position { x: number, y: number }
tag Burning                          -- tag: no value, no struct
```

- A component's **name is also a type name** (stated in O-07's constraint: a built-in component name must not collide with this rule or with Roblox globals).
- Compilation: each component/tag becomes one `world:component()` id created by the generated registry in **fixed declaration order** (Q8: same order ⇒ same ids in every world; the registry file is how "ids registered in the same order in every world" is achieved — claim tagged `verified (Q8 run)`).

### 2.3 Relations

```mple
relation Likes            -- a relationship (an entity usable as pair first)
relation Parent @exclusive { }   -- exclusive: one target at a time (O-07 area, Q6)
```

- `@exclusive` maps to `jecs.Exclusive` (Q6 run: adding a second target removes the previous pair).
- Deleting a target follows jecs cleanup: default **removes** pairs; `ChildOf`-like defaults may **delete** holders (Q6/Q7 runs: built-in `ChildOf` deletes children when the parent is deleted). Maple relations use the default `Remove` cleanup unless a later round adds a cleanup attribute (needs owner decision, §13).

### 2.4 Resources (O-06)

```mple
resource GameClock { t: number }
```

- **Creation:** `Main.resource(GameClock, { t = 0 })` (owner decision O-06 — *not* `Main.add`). Semantics: if absent, `set(GameClock, GameClock, value)` (Q11 pattern); if present, this is a **programming error** in debug (runtime assert) and a no-op in release [designed here].
- **Read:** `Main.get(GameClock)` (O-06 confirms the draft's `get` unless changed — not changed) → `world:get(GameClock, GameClock)`, returns `nil` if absent; `Main.get(GameClock)` in an expression that needs a value must be after `Main.resource` or guarded (compile warning `MAPLE05xx resource possibly unset` is **not** generated — reading nil is Luau's own behaviour; documented, not diagnosed) [designed here].
- Resources are stored on the component entity itself (Q11 run) — one id per resource, per world.

### 2.5 Entities

```mple
entity slime {                    -- named: checked against struct "Slime" (O-01)
    Health = { hp = 10 },
    Position = { x = 0, y = 0 },
    Burning                        -- tag: presence only
}

entity {                          -- anonymous: no struct check (O-01)
    Health = { hp = 1 }
}

local e: Slime = entity { Health = { hp = 5 } }   -- explicit annotation: struct check (O-01, decided)
```

- **O-01 (owner):** `struct` is *not* written in the entity syntax; the compiler compares **by name**. The match ignores the case of the first letter (`slime` ↔ `Slime`) [supervising reading, adopted]. An anonymous `entity { … }` has no struct check. **Decided (D008):** `local e: Slime = entity { … }` *does* give an explicit check: the annotation must name a declared struct whose fields cover the provided component values (extra known components allowed; missing struct fields allowed only if the component carries its own struct).
- Methods on an entity value (`e`): `e.set(Comp, v)`, `e.add(Comp)`, `e.get(Comp)`, `e.has(Comp)`, `e.remove(Comp)`, `e.despawn()` — all rewrite to the explicit jecs call on the entity's world (Q10: `set` stores by reference).
- `e` is a plain number at runtime (Q1) with a branded Luau type (Q13).

---

## 3. Components in code: reads, writes, rewrites (O-03, Q2, Q5)

```mple
on Update() {
    for e, hp in query Health {          -- query syntax §4
        hp -= 1                          -- O-03: rewritten to set
    }
    for e, pos in query Position {
        pos.x += 1                       -- table component: in-place (Q2 run: mutates stored value)
    }
}
```

Rules:

1. **Loop variable holding a non-table component value** (`Health: number`): any assignment/compound assignment (`hp = …`, `hp -= 1`, `hp += …`) is rewritten to `world:set(e, Health, <expr>)` on the world the binding came from (O-03). The explicit `e.set(Component, value)` form is also supported (O-03).
2. **Table component** (struct-backed, Q2/Q10: stored by reference): field mutation `pos.x += 1` is kept as in-place mutation — it mutates the stored table (Q2 run).
3. **`on change` hooks and in-place mutation (Q5):** an in-place field mutation does **NOT** fire jecs's change hook — only an explicit `set` does (Q5 run: `in-place mutation fired change hook: false`). Therefore:
   - The spec documents plainly: `on change` fires on `set` (including the O-03 rewrite), never on in-place field writes.
   - A user who needs a change notification after in-place mutation must call `e.set(Comp, value)` (or re-`set` the same table — Q5: `world:set` on an existing component fires `OnChange`).
   - **Warning** (`MAPLE05xx`, warn level): `on change` handler exists for component C *and* the same file mutates a table component in place — "in-place mutation does not fire `on change`; use `set`" [designed here; detection is syntactic and best-effort, documented as such].
4. Scalar loop-variable assignment that is **not** rewritten (type unknown at compile time, e.g. a `var` of type `any`): compile error `MAPLE05xx` telling the user to write `e.set(...)` explicitly [designed here].

---

## 4. Queries

### 4.1 Syntax

```mple
query Health, Position                  -- simple, inline (a "named query" is bound to a local)
local q = query Health :with Buff :without Frozen   -- hmm: see grammar; filters after terms

for e, hp, pos in query Health, Position { … }      -- loop form
```

Maple's own **query body** form (the brace body described in O-04):

```mple
for e in query {
    Health
    & Buff                 -- with
    - Frozen               -- without   (- and ! are aliases)
    ! Frozen               -- without (alias)
    ? Mana                 -- optional: value may be absent (§4.3)
    + Health               -- explicit positive term (alias of a plain term; §13)
} { … }
```

### 4.2 Grammar (Maple-specific constructs)

```ebnf
QueryExpr   = "query" ( QueryInline | QueryBody ) ;
QueryInline = TermList ;
QueryBody   = "{" { QueryTermLine } "}" ;          -- multi-line; see comma rule §5
TermList    = QueryTerm { "," QueryTerm } ;        -- one line => commas required (O-04)

QueryTerm   = [ Prefix ] Primary ;
Prefix      = "-" | "!" | "&" | "?" | "+" ;        -- O-04 lexing rule below
Primary     = ComponentName
            | StructName
            | TagName
            | RelationName                          -- pair term, §6
            | "pair" "(" RelationName "," Target ")" ;

QueryLoop   = "for" [ EntityVar [ "," Binding { "," Binding } ] ] "in" QueryExpr Block ;
Binding     = Identifier ;
```

**Lexing rule for query terms (O-04):** inside a `{ … }` query body there are **no binary operators**. A prefix character immediately followed by a term identifier at any position where a term may start (line start after a newline, or after a `,` on a one-line body) begins a new term; `+ - ! & ?` are *prefix term operators*, never infix. Because a term may start at a line start with a prefix operator, `Position` newline `-Velocity` is **two terms** (O-04's confirmed implication). On a **single-line** body items are separated by `,` (O-04 comma rule); on a multi-line body commas are optional everywhere.

### 4.3 Term semantics (mapped to jecs, Q4)

| Term | jecs mapping | Evidence |
|---|---|---|
| `T` (plain) | query term `T` (required) | Q4 |
| `& T` | `query:with(T)` | Q4 run (filter works) |
| `- T`, `! T` | `query:without(T)` | Q4 run |
| `? T` | **not a jecs term** — generated loop omits `T` from the query and binds `world:get(e, T)` (may be `nil`) | Q4 run: jecs has **no** `optional` method |
| `+ T` | plain required term (explicit positive) | [designed here]; see §13 |
| `pair(R, X)` / relation terms | `jecs.pair(R, X)`, wildcard via `jecs.w` when `X` is `_` | Q6 run |

Read-only: jecs has **no** read-only query modifier (Q4 run) — read-only is a Maple **compile-time concept only**: a `const`-like binding produced by a query loop may not be assigned (Maple diagnostic), it does not change runtime storage.

**Named queries:** `local q = query Health` stores a query object; `q` may be `:cached()` — **`@cached` attribute**: `local q = query Health @cached { … }` creates `world:query(...):cached()` (Q3: exists, auto-invalidates on archetype create/delete, error only for a query with no positive/with term). Cached queries are re-iterable (Q14).

**Iteration safety (D004, Q12):** mutating/removing/despawning **the current entity** inside its loop is supported (runs: cases 1, 2, 3, 6 safe). Mutating **another** entity's components inside a loop is **unsafe** (run: one entity skipped, one visited twice) — documented, with the collect-then-apply workaround; the compiler does not buffer silently. New entities created during a loop do not join it (Q12 case4).

---

## 5. The comma rule (O-04, owner)

For **Maple's own brace bodies only** — entity bodies, query bodies, component/struct/event bodies, `@schedule`, `@world`, hook bodies, observe bodies:

- `{ … }` **on one line** → items **must** be separated by `,`.
- `{ … }` **spanning several lines** → commas are **optional everywhere**.

Luau's own tables and syntax keep Luau's rules. (Grammar sketches above follow this: `TermList` one-line vs `QueryBody` multi-line.)

---

## 6. Relationships in code

```mple
entity child {
    Parent = parent,                    -- pair in an entity body (relation field)
}
e.set(Likes, target)                    -- jecs.pair(Likes, target) (Q6)
for e in query { pair(Likes, _) } { }   -- wildcard target (jecs.w)
local p = e.get(Parent)                 -- target entity or nil (Q7/Q6: world:target)
```

- `@exclusive` relations: `set` with a new target replaces the old pair (Q6 run) — no Maple work needed.
- Deleting entities/relations follows jecs cleanup (Q6/Q7 runs); Maple documents the defaults (§2.3).

---

## 7. Systems, phases and `schedule` (O-05, Q15)

### 7.1 Declaring handlers

```mple
system Ticker {
    on Update() {                       -- a frame phase (must be declared in @schedule)
        for e, hp in query Health { hp -= 1 }
    }
    on Startup() { … }                  -- built-in startup hook (below)
}
```

Handlers may also sit at file top level without a `system` wrapper [designed here]; `system <Name> { … }` is a named grouping that owns enable/disable state (§7.4) and gives the scheduler a stable sort key.

**Built-in phase names (the only ones Maple provides — O-05):** `PreStartup`, `Startup`, `PostStartup`, `Ready`. Everything else (e.g. `Update`, `Render`, `Physics`) **must be declared in the `@schedule` file**; `on <Phase>` with an undeclared phase is a **compile error** `MAPLE05xx undeclared phase 'X' (declare it in the @schedule file)` [designed here; golden feature 6 shows the passing case and describes the diagnostic].

### 7.2 The `@schedule` file

```mple
@schedule
{
    -- startup phases run in this listed order, once, before frames:
    PreStartup
    Startup
    PostStartup
    Ready

    -- one block per RunService event; each block is a "schedule";
    -- the FIRST block below is the HOME schedule (O-08 buffer rotation):
    on Heartbeat {
        Update
        Physics
    }
    on PreRender {
        Render
    }
    on Stepped {
        Legacy
    }
}
```

Rules:

- **Phase declaration:** a bare name line inside `@schedule` declares a startup phase; `on <Event> { <Phase…> }` declares frame phases **for that event** and orders them: within one event, **listed order = phase order** (the order the user asked for; O-05: "A user who needs an order declares another phase and uses the phase order of the `@schedule` file"). The same phase name may appear under only one event; listing a phase under two events is an error [designed here].
- **Every usable RunService event must be nameable (O-08):** the eight events of Q15c (`Heartbeat`, `PostSimulation`, `PreAnimation`, `PreSimulation`, `Stepped`, `PreRender`, `RenderStepped`, `Rollback`). `Misprediction` and `RobloxGuiFocusedChanged` are **compile errors** (not usable: Q15c — connect fails / security). Side validation: `PreRender`, `RenderStepped` are client-only; `Rollback` allowed on both (caveat D006); the rest both sides.
- **Handler arguments:** `on Heartbeat(dt)` receives the event's official arguments (Q15b table: `dt: number`; `Stepped` gets `(time, dt)`; etc.). Omitting them is fine.
- **Order inside one phase is not promised (O-05):** the language does not order handlers of the same phase, in the same file or across files. The implementation still sorts reproducibly — **decided (D009):** by `(system/file path, line)` — so bugs are reproducible; the docs say plainly *not to rely on it*. No read/write conflict check exists (O-05; a future one goes to `BACKLOG.md`).

### 7.3 Startup hooks and file lists (golden feature 7)

- `PreStartup → Startup → PostStartup → Ready` run once, in that order, before any frame schedule.
- Within a phase, handlers run sorted by `(file path, line)` — the **file list** is the set of files that declare handlers for that phase, discovered by the project index and required explicitly by the generated bootstrap (Mint's pattern: `DECISIONS.md:128` — explicit requires so lazy registries still register).
- Errors in one handler are warned and do not stop the others (Mint's rule, adapted) [designed here].

### 7.4 Enable/disable and fixed timestep (golden feature 6)

Runtime API (generated `Main` module surface):

```lua
Main.schedule.enable("Update")      -- phase on/off
Main.schedule.disable("Update")
Main.schedule.setFixed(1/60, 5)     -- fixed timestep for a phase: step 1/60s, max 5 catch-up steps per tick
```

- Fixed timestep: accumulator with a **cap on catch-up steps** (excess time is dropped after the cap and a debug warning is printed) [designed here].
- Disabled phases: their handlers do not run; their events still tick (buffer rotation happens regardless — O-08 depends on home-schedule ticks).

### 7.5 Reproducible-but-unpromised order (O-05, D009)

Sort key: `(file path lexicographic, line ascending)` for top-level handlers; systems sort by their own `(path, line)` and their handlers keep declaration order inside. This is an implementation detail, recorded so runs are reproducible; **the spec promises nothing** (O-05).

---

## 8. Events, `emit`, and buffers (O-08)

```mple
event Damage { amount: number, source: entity }     -- event declaration [designed shape]

-- in a handler:
emit Damage { amount = 10, source = e } to nearby except e
emit Score { } to all
```

- **Declaration:** `event Name { field: type, … }` (struct-like body, comma rule §5). Event payloads are plain tables (no world ids required; `entity` fields are plain numbers — Q1).
- **`emit … to … [except …]`:** `to` selects an audience: `all`, `server`, `client`, or a query/entity set [designed here — the draft is absent, so the audience vocabulary is Maple's design; minimal set is `all|server|client` plus an entity list; provisional, §13].
- **Double buffer with cursors (O-08, owner-accepted):** every event type lives in a double buffer that **rotates at the end of the home schedule** (the **first** `on <Event> { … }` block in the `@schedule` file; no override in Round 1). Every `for ev in events Damage { … }` site keeps its **own cursor**, so each reader sees each event exactly once even if its schedule ticks at another rate. Downside (owner-noted): one cursor variable per reader site in generated code; an event lives **up to two home ticks**.
- `for ev in events X { … }` reads the buffer through the reader's cursor (Q1: payload fields are plain values/numbers).

```ebnf
EmitStmt    = "emit" EventName ObjectBody [ "to" Audience { "," Audience } ] [ "except" AudienceList ] ;
EventLoop   = "for" Identifier "in" "events" EventName Block ;
Audience    = "all" | "server" | "client" | QueryExpr | Identifier ;
```

---

## 9. Hooks, `observe`, and lifecycle (Q5, Q9)

### 9.1 Component hooks

```mple
component Health { hp: number }

on add Health(e, v) { … }            -- after the component is set on e
on change Health(e, v) { … }         -- only on explicit set (Q5, §3)
on remove Health(e) { … }            -- before removal; delete flag exposed as third arg in generated code
```

- Maps to `world:added(Comp, fn)` / `world:removed(Comp, fn)` / `world:changed(Comp, fn)` (Q5/Q9 run — `world:changed` is the multi-listener signal API and also wires listeners registered after the component already has values; a raw `world:set(Comp, jecs.OnChange, fn)` only wires when registered before the component record exists (M3 run evidence; spike beats the first draft of this line). **If a second `on add Health` appears, compile error** `MAPLE05xx duplicate hook` [designed here]; use `observe` for multi-subscriber needs).
- Signature: `(e, value)` for add/change; `(e)` for remove, with `delete: boolean?` available as a third parameter [designed here, matches Q5].
- Hooks must not perform structural changes (Q5: jecs warns/guards; `how_to/110_hooks` — use deferred work). Maple documents this and generates a debug-mode warning when a hook body contains `set/add/remove/despawn` on another entity? **No** — too clever for Round 1: documented only [designed here].

### 9.2 Entity lifecycle hooks

```mple
on spawn(e) { … }        -- when an entity value is produced by `entity { }` forms in this scope? 
on despawn(e) { … }      -- before jecs delete
```

**[designed here]** Minimal Round 1 semantics: `on despawn(e)` runs before `e.despawn()` / generated delete, for entities of declared structs; `on spawn(e)` runs after an `entity { … }` construction *in the same file's constructors* — global "any entity spawns" hooks need the multi-term observer (Q9) and are **not** promised in Round 1 (they belong to `observe`, below) [designed here; listed in §13].

### 9.3 `observe enter/leave` (multi-term observer, Q9)

```mple
observe {
    Health, Position        -- entering: has both; leaving: loses either
} {
    on enter(e, hp, pos) { … }
    on leave(e) { … }
}
```

- jecs has **no public multi-term observer** (Q9 run: `world.observer` nil; archetype hooks are internal-only and error if poked).
- **Implementation basis (Q9 conclusion, prototype in M4):** per-component `added`/`removed` signals + a membership set for the observer's query, seeded at creation, transitions fire enter/leave; entity deletion clears membership via `removed(…, delete=true)`. Hook callbacks run inside world operations → observer reactions must not make structural changes directly (defer, Q5/`how_to/110`).
- `observe` bodies use the brace comma rule (§5).

---

## 10. Services, `@collection` / `@linked` (O-07), and instances

```mple
@collection tag X on Workspace     -- every Instance with CollectionService tag "X"
@linked Part on p.Base             -- bind an Instance reachable from an entity field [designed shape]
```

- **O-07 (owner):** when an Instance gains the tag, look up whether an entity already exists for that Instance; create one **only if not**. The Instance is stored in a **built-in Maple component**.
- **Built-in component name: `InstanceRef`** (D010): proposed per O-07's instruction after checking collisions — `Instance` would collide with the Roblox global and with "component name = type name"; `Ref` is too generic (supervising recommendation adopted); `InstanceRef` collides with nothing in Roblox globals, jecs exports (B1/Q-list) or the type rule.
- The instance is a `RobloxGlobalScriptInstance`-typed value in Luau (unverified naming: the Luau type of an Instance is `Instance`; exact type narrowing is luau-lsp's job) — **unverified** beyond: `InstanceRef` holds the Instance by reference (Q10-style reference semantics at the Maple level).
- **Lookup-or-create** against a **fake CollectionService** in Lune tests (M3 feature 12 — hand-made fixture, labelled); real Roblox behaviour is an owner check, not verified here.
- Services are reached through a service seam like Mint's `Services` (audit §3): generated code calls `Services.get("RunService")` etc., tests inject fakes (M3 feature 6 uses a fake RunService).

```ebnf
CollectionAttr = "@collection" "tag" Identifier [ "on" ServicePath ] ;
LinkedAttr     = "@linked" Identifier [ "on" PathExpr ] ;
```

---

## 11. Codegen surface (what the compiler emits)

Readable Luau, using `vendor/jecs` and `maple/runtime`:

- **Registry:** one generated module listing every component/tag/relation/resource **in declaration order** (Q8), creating ids once per world (default world in Round 1), with names attached (`jecs.meta(…, jecs.Name, …)` for debug).
- **Entry points per side:** per side, a generated bootstrap that (a) requires the registry, (b) requires the file list of each startup phase in `(path, line)` order (§7.3), (c) runs `PreStartup → Startup → PostStartup → Ready`, (d) connects one handler per usable RunService event named in `@schedule` (one connection per event — the Mint scheduler shape, audit §3), (e) installs event-buffer rotation at the home schedule's tick.
- **Per source file:** a module holding its handlers; `on <Phase>` handlers are functions registered with the scheduler; `emit` writes into the double buffer; query loops compile to `world:query` loops with the rewrites of §3.
- Readability criteria (for `CODEGEN_NOTES.md`, M3): one construct → one obvious Luau construct; no clever aliasing; every rewrite (O-03, optional terms, buffers) is explainable in one sentence; line correspondence to `.mple` kept where cheap.

---

## 12. Multi-world (deferred) — what the syntax keeps free

- `in <World>` is accepted by the grammar wherever `[in]` is marked (world files, `entity … in W`, handlers) and currently **ignored** with no effect (design-only, per inputs §5).
- The default-world fallback (O-02) means future `in` support is purely additive: expressions without `in` keep meaning the default world forever.
- What the design needs later (not this round): id mapping across worlds (the reason it was deferred — conflicts with zero-overhead/readable output), per-world registries (Q8 says ids are per world and must be registered in the same order — a per-world registry file), cross-world `emit` (currently `to server|client` assumes one world per VM).
- Nothing in this spec's generated layout hard-codes a single world beyond "Round 1 default world": the registry module is parameterised by world instance at load time (the generated code takes `world` as an argument) so multi-world does not require a format change later [designed here].

---

## 13. Needs owner decision (build on the recommendation; do not block)

| # | Question | Options | Recommendation | Downside |
|---|---|---|---|---|
| N1 | `+` prefix in query bodies: meaning? (draft absent; O-04 lists it as a prefix) | (a) explicit positive term (alias), (b) "changed since last tick" filter, (c) drop it from the grammar | **(a)** alias of a plain term | if the draft meant (b), later change breaks source |
| N2 | `emit … to/except` audience vocabulary | (a) `all\|server\|client` + entity list, (b) query audiences only, (c) Mint-style remotes only | **(a)** minimal | may grow; syntax is provisional |
| N3 | `Rollback` as a schedule target | (a) include with caveat (D006), (b) gate it like Mint | **(a)** | handlers may never fire |
| N4 | Relation cleanup attribute (`@onDelete delete\|remove`) | (a) defer entirely (defaults only), (b) add attribute in Round 1 | **(a)** defer | users of `Delete` cleanup must wait |
| N5 | `on spawn` global vs per-constructor (§9.2) | (a) constructor-local only in Round 1, (b) build on observer now | **(a)** | less power until M4 observer lands |
| N6 | Duplicate component hooks (jecs allows one) | (a) compile error, (b) generate signal-style fan-out via `world:added` | **(a)** error (Q5: one hook) | users must switch to `observe`/signals |

---

## 14. Claims table (jecs / Roblox / Luau statements)

The draft file is absent (provenance note), so this table covers **every external claim this spec relies on**, drawn from `ROUND0_PLAN.md`, `ROUND0_INPUTS.md` and the spec text above. Tags: `verified (id)` = spike run/source evidence in `ROUND0_SPIKE.md`; `contradicted (id)` = spike disproved it; `unverified` = nobody has checked.

| # | Claim | Tag |
|---|---|---|
| C1 | `EntityId` is a plain number (i53 = id + generation×mask) | **verified (Q1)** |
| C2 | Query iteration yields stored references for tables; scalars are values | **verified (Q2)** |
| C3 | `Query:cached()` exists; auto-invalidates via archetype observers; errors only with no positive/with term | **verified (Q3)** |
| C4 | Query modifiers are `with`/`without` only; no optional, no read-only | **verified (Q4)** |
| C5 | Hooks: `OnAdd/OnChange/OnRemove` one per component; signals `added/changed/removed` multi-listener; in-place mutation fires nothing | **verified (Q5)** |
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
| C19 | jecs docs claim "ids must be registered in the same order in every world" (inputs §7) | **verified in effect (Q8 run)** — order determines ids; "must" is a correctness requirement of sharing ids, confirmed by the id-reuse runs |
| C20 | Wally package `ukendio/jecs` = 1.0.15, MIT (license conflict in inputs §7 resolved in favour of the vendored `LICENSE` file) | **verified (B1)** |
| C21 | CollectionService tag lookup-or-create semantics on real Roblox | **unverified** (fake service only in M3; owner check) |
| C22 | Studio behaves like the Lune fake RunService for scheduling | **unverified** (owner; no Studio check needed this round) |
| C23 | Luau `type function` syntax is accepted by Roblox Studio's analyzer | **unverified** (only luau-lsp 1.70.1+V2 verified, Q13) |
| C24 | `task.defer` availability/semantics used in hook guidance (how_to/110) | **unverified** here (quoted from vendored how-to, not run) |

Contradictions found by the spike: none against this spec's own statements (the draft that might have contradicted is absent); the spike **did** contradict one first-pass reading — `world:exists` looked like the existence API but is generation-blind (Q7), which is why this spec mandates `contains`.

---

## 15. Diagnostics used in this spec (codes provisional until M5's rename)

| Code | Meaning | Level |
|---|---|---|
| `MAPLE0501` | undeclared phase in `on <Phase>` | error |
| `MAPLE0502` | event not usable / not available on this file's side | error |
| `MAPLE0503` | struct mismatch on named/annotated entity (O-01) | error |
| `MAPLE0504` | assignment to a loop binding whose component type is unknown — write `e.set(...)` | error |
| `MAPLE0505` | duplicate component hook (jecs allows one) | error |
| `MAPLE0506` | phase declared under two events / redeclared | error |
| `MAPLE0507` | `Misprediction`/`RobloxGuiFocusedChanged` named in `@schedule` | error |
| `MAPLE0510` | in-place table mutation while an `on change` handler exists for that component | warn |
| `MAPLE0511` | mutation of a non-current entity inside a query loop (syntactic best effort) | warn |

(Exact numbering is confirmed in Round 1 against Mint's catalog patterns; M5 owns the prefix.)

---

## 16. Acceptance checklist for M2

- [x] O-01 … O-11 each has a visible status: O-01 §2.5 + D008; O-02 §1.3; O-03 §3; O-04 §4.2/§5; O-05 §7; O-06 §2.4; O-07 §10 + D010; O-08 §7.2/§8; O-09 §0/§10; O-10 §17; O-11 §0.
- [x] Every jecs/Roblox/Luau claim is tagged (§14).
- [x] `git diff` of `SPEC_DRAFT_v1.md` is empty — vacuous; file absent (provenance note).
- [x] Grammar sketch covers every construct class the plan lists: file kinds §1.1, declarations §2, attributes §1.2/§4/§6/§10, brace bodies §5, entity bodies §2.5, query bodies/terms §4.2, relationships §6, hooks §9.1, observe §9.3, events §8, `emit to/except` §8, services §10. **Examples that cannot be covered:** none can be checked against the draft's examples because the draft file does not exist; every example *in this spec* parses under §4.2/§5 rules.

---

## 17. Replication (design-only this round; O-10)

Full design in `docs/maple/REPLICATION_DESIGN.md` (M4). Spec-level rules:

- `@remote(client -> server)` events: a client-sent `EntityId` is **never trusted** (O-10). Generated receive code validates, before user code runs: (1) the id **exists** — using generation-aware existence (Q7: `contains`, never `exists`), (2) later: the sender is allowed to see it (checklist adapted from Mint's `docs/MINT/docs/REPLICATION.md`).
- `@replicated` filtering, `net.allow`/`net.deny`, initial snapshots and cleanup: transport-agnostic interface, no transport chosen this round (inputs §5 open item).
- Validation depends on jecs facts C1 (ids are numbers), C7 (generations), C10 (reference storage) — all verified.
