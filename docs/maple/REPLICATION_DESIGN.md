# REPLICATION_DESIGN.md — Maple replication design (B4, design only; re-aligned per O-15)

**No replication code exists this round** (plan §7 defers it; none was
promised). This is the design the owner's O-15 decision pins down: `@replicated`
levels, runtime `net.allow` / `net.deny`, default **nobody**, snapshot and
cleanup semantics, `@remote` events with `to` / `except` — following the draft
(`SPEC_DRAFT_v2.md` §8.4–8.5) instead of the Round 0 project-file config, which
is **dropped** (O-15). The adapted security checklist (O-10) and the jecs facts
table are kept. Everything marked **[designed here]** is provisional.

Precedence: O-15 / inputs (owner) > spike facts (ROUND0_SPIKE) > draft §8.4–8.5
> this document.

## 1. What Maple replication is (scope, draft §8.4–8.5)

1. **`@replicated` on components** — which components the server sends to
   which clients, decided at runtime per entity (and optionally per component):

   ```maple
   @replicated component SecretRole: string                              -- nobody (default)
   @replicated(all) component Health: number
   @replicated(all, unreliable) component Position { x: number, y: number, z: number }
   @replicated(owner) component Inventory { items: { string } }
   ```

2. **`net.allow` / `net.deny`** — runtime visibility, fail-closed:

   ```maple
   net.allow(e, player)
   net.allow(e, { player1, player2 })
   net.allow(e, SecretRole, { player1, player2 })   -- per component
   net.deny(e, player)
   ```

3. **`@remote` events** — the only events that cross the boundary, with
   audiences:

   ```maple
   @remote(client -> server) event AttackRequest { target: EntityId }
   @remote(server -> client) event PlayVfx { pos: Vector3, kind: string }

   emit PlayVfx { pos = p, kind = "hit" }                    -- all allowed viewers
   emit PlayVfx { ... } to player                            -- one player
   emit PlayVfx { ... } to { player1, player2 }
   emit PlayVfx { ... } except attacker
   ```

   Plain (non-`@remote`) events have **no audience** — `to` / `except` on them
   is a compile error (O-14b; SPEC §7.3).

Not in scope: transport choice (needs-owner **N7**, inputs §5), replay
protection (same as Mint §9a), multi-world routing (SPEC §11), replication
*code* (Round 1+).

## 2. Transport-agnostic interface (what codegen targets)

Codegen never names a transport. It emits calls into a small runtime surface
(the Maple analogue of Mint's `Net`, REPLICATION.md §3):

```
Net.declare(spec)             -- register a channel (name, direction, validator)
Net.send(channel, payload)    -- fire and forget, either direction
Net.request(channel, payload) -- client->server only; timeout -> nil
Net.handle(spec, fn)          -- server: rate-limit -> validate -> pcall (Mint order)
Net.snapshot(entity)          -- build+send the initial visibility snapshot (§4)
Net.cleanup(entity, viewer)   -- send despawn/hide for a denied/removed viewer (§4)
```

The transport plugs in behind this interface (RemoteEvent today, buffers later)
exactly as Mint's `trait Backend` seam does (REPLICATION.md §9a): facades and
validators do not change when the transport does. **No transport is selected**
(open question 1 / N7).

## 3. `@replicated` levels (component level, draft §8.4)

| level | meaning |
|---|---|
| `@replicated` (no level) | **nobody** sees it until `net.allow` grants — the fail-closed default (O-15) |
| `@replicated(all)` | every client with entity visibility receives it |
| `@replicated(all, unreliable)` | same, over the unreliable channel (ordering not promised) |
| `@replicated(owner)` | only the entity's owner (owner identity: open question 4) |

- **Filtering happens at write time on the server:** when a replicated
  component changes, the server sends a delta to the viewers allowed for that
  entity (§4). The client's receive path writes with `world:set` — never
  in-place — so local observers fire (spike Q5: in-place mutation fires no
  hook).
- **Direction rule:** a client writing a `@replicated` component is a compile
  diagnostic (`MAPLE0514`-class; SPEC §13); server writes are free.
- **Which components:** any `@replicated`-annotated component; visibility is
  the intersection of the level and the runtime `net.allow` set (§4).

## 4. Runtime visibility: `net.allow` / `net.deny` (O-15)

- **Default: nobody.** An entity with only `@replicated` (no level) or with a
  level but no matching `net.allow` sends nothing. The Round 0 project-file
  `net { allow, deny }` configuration is **dropped** — visibility is decided
  in game code at runtime (O-15).
- **`net.allow(e, player)`** — grants viewer rights for entity `e`:
  - the runtime immediately sends an **initial snapshot** of `e`'s replicated
    components (per level; §5) so the client never sees a half-entity;
  - subsequent deltas for `e` go to that viewer.
- **`net.allow(e, Comp, players)`** — per-component grant: only `Comp`'s
  deltas for `e` go to those players (component-scoped visibility on top of
  the entity grant).
- **`net.deny(e, player)`** — revokes: the runtime sends a **cleanup** for
  `e` to that player (despawn the mirror, or hide if the entity also has
  visible non-replicated presence — §5) so no ghosts remain, then stops
  deltas. Deny wins over allow for the same (entity, player).
- Evaluated per (entity, player[, component]) at call time — no registration
  time snapshot of policy (that was the project-file model, dropped).

## 5. Initial snapshots and cleanup (on jecs)

**Snapshot on `net.allow` (server side):** for the granted entity, walk its
replicated components (level + per-component grants) and send one
`Snapshot { entity, fields… }` built from `world:get` results. jecs facts
used: ids are plain numbers per world (Q8) — the snapshot serialises **field
values only**, never raw jecs ids; the receiving side maps ids through its own
registry (§7).

**Cleanup on `net.deny` / server despawn (client side):** the client's mirror
must not outlive the server's entity:

1. **explicit message (chosen):** `Despawn { entity }` alongside every deny
   and every server-side delete of a replicated root — simple,
   transport-agnostic, no jecs internals needed; idempotent because dead ops
   are silent no-ops (Q8);
2. **mirror-world jecs policies (later optimisation):** rely on `ChildOf` /
   `OnDeleteTarget` cleanup (Q6) *only if* the mirror world is constructed so
   the same policies apply — **unverified for cross-world mirroring** (open
   question 3).

Cleanup of the *server's* side uses ordinary jecs deletion (Q6 evidence).

## 6. Security checklist (adapted from Mint REPLICATION.md §8, O-10)

Mint's checklist is about `@remote` parameters. Maple's first networked
surface is `@remote` payloads plus client-sent ids; the checklist is adapted
property-by-property:

| # | Property (Mint §8) | Maple adaptation | Holds how |
|---|---|---|---|
| 1 | server never trusts client values | a client-sent `EntityId` is **never trusted** (O-10) | generated receive code runs **before user code**: (a) existence via generation-aware `world:contains` — **never `exists`** (Q7: stale set aliases recycled entity); (b) later, sender-visibility ("may this sender see/use this id") when worlds share an id space; parameters validated like Mint §4 (types, bounds, `hasExactFields`) |
| 2 | only compiler-generated names reach handlers | only `@remote` channels that pass direction and validation are registered | deny-by-construction: plain events never cross the wire; unknown channel names are never read; `net.deny` removes visibility, not handlers (§4) |
| 3 | a client cannot crash the server | same: validate, then `pcall`, before user code | `Net.handle` order (rate → validate → pcall, Mint §3) is kept verbatim; payload depth/size caps before iteration |
| 4 | rate limits per player per remote | unchanged — one token bucket per (channel, sender) | in-process, cleaned on leave (Mint's model; a guard, not a guarantee) |
| 5 | server handler errors never return to the client | `emit`-driven handlers have no reply path; `request` returns `nil` on error | `pcall` result discarded; debug warn with one message + traceback (Mint D069 behaviour) |
| 6 | requests cannot leak partial values | same for `request`; snapshots are built fully before send | build-then-send, no streaming |

Plus Mint's standing limits that also apply (§9a): validation is not
authorisation (handlers enforce game rules); no replay protection (an
idempotency key is the caller's job); no cross-channel ordering.

## 7. jecs facts this design depends on (all from the spike — ROUND0_SPIKE.md)

| fact | where used |
|---|---|
| ids are numbers, registered per world in the same order (Q8) | snapshot id mapping: each side re-registers components in registry order; no id crosses the wire as a raw jecs id |
| `contains` is generation-aware; `exists` can alias a recycled entity (Q7) | **every** client-sent id check uses `contains` (checklist row 1) |
| `ChildOf` deletes children; `OnDeleteTarget` policies (Q6) | optional mirror cleanup (§5 option 2) |
| in-place mutation fires no hook (Q5) | receive path writes via `world:set` only |
| `world:changed` is multi-listener; raw `OnChange` registration is order-sensitive (C25) | replicated-field observers use `world:changed` (SPEC §7.1) |
| hooks run inside world operations (Q5 / how_to/110) | receive handlers defer structural work to the schedule tick (D004 pattern) |
| dead ops are silent no-ops (Q8) | a stale/duplicate `Despawn` is harmless; idempotent by construction |

## 8. Open questions (owner / later rounds)

1. **Transport choice (needs-owner N7)** — Roblox native RemoteEvent first
   (recommended), Blink, ByteNetMax, or custom buffers (inputs §5). Nothing
   above depends on it.
2. **Id space across worlds / sender-visibility** — O-10's second phase
   ("sender is allowed to see it") needs a shared id vocabulary; SPEC §11
   defers id mapping across worlds. Until then only `contains`-style
   existence is checked.
3. **Mirror cleanup via jecs policies (§5 option 2)** — unverified; needs a
   prototype against two worlds before replacing explicit `Despawn`.
4. **Owner identity for `@replicated(owner)`** — how a viewer becomes "the
   owner" (assignment API, join order, per-component overrides) is not in the
   draft; `net.allow(e, player)` grants may serve as the owner signal, or a
   separate `net.own(e, player)` may be needed [designed here].
5. **Snapshot granularity** — one full snapshot per `net.allow` (assumed) vs
   dirty-field deltas from the first grant; delta coalescing is unspecified.
   **`unreliable` ordering** — per-component ordering under packet loss is
   the transport's business (N7), not the design's.

## 9. What would validate this design (later rounds, not now)

- a two-world Lune prototype: one transport-agnostic `Net` fake, a snapshot
  round-trip on `net.allow`, a cleanup on `net.deny`, a client-sent stale id
  rejected by `contains`;
- the adapted checklist rows as executable tests (each row becomes a test once
  a transport exists);
- Mint's §11-style facade spike re-run for Maple's channel facades when the
  syntax is fixed.
