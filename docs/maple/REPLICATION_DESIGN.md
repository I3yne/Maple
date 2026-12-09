# REPLICATION_DESIGN.md — Maple replication design (M4, design only)

**Round 0 does not implement replication.** This document is the design the
plan asks for: how `@replicated` filtering, `net.allow`/`net.deny`, initial
snapshots and cleanup could work **on jecs**, given the spike's run facts; the
adapted security checklist from Mint's `docs/MINT/docs/REPLICATION.md`
(read-only, §8); a transport-agnostic interface; the jecs facts it depends on;
and the open questions. No replication code exists (and none was promised).

Everything marked **[designed here]** is provisional and needs owner review,
like SPEC §13's vocabulary.

## 1. What Maple replication is (scope)

Mint implements `@remote` remotes between a `@server` class and a `@client`
class (facade + validators + `Net`, REPLICATION.md §1–§7). Maple's round-1
scope is different and smaller — it follows from SPEC §8/§11/§13:

1. **`emit … to server|client`** — an event audience crosses the world
   boundary (SPEC §8; Round 1 assumes one world per VM, cross-world `emit` is
   explicitly later — SPEC §11).
2. **`@replicated` fields** — a component field the server owns and clients
   receive (Mint's §9a measured `@replicated` as *accepted and inert*; Maple
   gives it meaning, see §3).
3. **`net.allow` / `net.deny`** — per-side/per-event admission config
   (provisional surface, `[designed here]`).

Not in scope: choosing a transport (open item, inputs §5), buffer backend
(Mint's seam), replay protection (same as Mint §9a), multi-world routing.

## 2. Transport-agnostic interface (what codegen targets)

Codegen never names a transport. It emits calls into a small runtime surface
(the Maple analogue of Mint's `Net`, REPLICATION.md §3):

```
Net.declare(spec)            -- register a channel (name, direction, validator)
Net.send(channel, payload)   -- fire and forget, either direction
Net.request(channel, payload): reply?   -- client->server only, timeout -> nil
Net.handle(spec, fn)         -- server: rate-limit -> validate -> pcall (Mint order)
Net.setFilter(fn)            -- installed by @replicated/net.allow filtering (§4)
```

The transport plugs in behind this interface (RemoteEvent today, buffers later)
exactly as Mint's `trait Backend` seam does (REPLICATION.md §9a): facades and
validators do not change when the transport does. **No transport is selected
this round.**

## 3. `@replicated` filtering (field level)

Proposal `[designed here]`, built on SPEC §8 audiences:

- `@replicated var Health: number = 10` on a component struct field marks the
  field *server-owned, client-visible*.
- **Filtering** happens at write time on the owner side: when a replicated
  field changes, the server emits a delta event into the transport for the
  clients allowed by §4. The client's receive path writes into its local jecs
  world — through `world:set` (never in-place mutation, because in-place
  mutation fires no hook, Q9 — the receive path must go through `set` so local
  observers see it).
- **Direction rule:** a client writing a `@replicated` field is a compile
  diagnostic (provisional `MAPLE05xx`, SPEC §13); server writes are free.
- **Which fields** are replicated: only `@replicated`-annotated fields of
  components that are themselves reachable from a replicated root (§5).

## 4. `net.allow` / `net.deny`

Provisional config shape `[designed here]` (like Mint's §7 configuration,
which is a project file, not code):

```
net {
  allow = { "server -> client: Damage", "client -> server: Input" }
  deny  = { "client -> server: DebugDump" }   -- deny wins over allow
}
```

- Evaluated per channel (qualified name) and direction, once at `Net.declare`
  time — a denied channel is never registered, so no handler exists for it
  (checklist row 2 below).
- Default when neither list mentions a channel: **`allow` for
  `server -> client`, `deny` for `client -> server`** (fail-closed toward the
  server) `[designed here; owner may flip]`.
- Filtering is independent of `@replicated`: replicated fields always ride
  `server -> client`; `net.*` decides which *other* channels exist.

## 5. Initial snapshots and cleanup (on jecs)

**Snapshot on join (server side):** for each replicated root, walk the query
that reaches it (SPEC §4 terms + `ChildOf` chains) and send one
`Snapshot { root, fields… }` message built from `world:query` results. jecs
facts used: ids are plain numbers per world (Q8) — the snapshot serialises
**field values only**, never raw entity ids of *other* worlds; the receiving
side maps ids through its own registry (§7).

**Cleanup (client side):** when the server deletes a replicated root, the
client must delete its mirror. Options, in order of preference:

1. emit an explicit `Despawn { root }` message alongside `Snapshot` — simple,
   transport-agnostic, no jecs internals needed;
2. rely on jecs cleanup semantics (Q6: `ChildOf` deletes children,
   `OnDeleteTarget` policies) *only if* the mirror world is constructed so the
   same policies apply — attractive but **unverified for cross-world mirroring**
   (open question Q3).

Chosen for the design: (1), with (2) as a later optimisation. Cleanup of the
*server's* side uses ordinary jecs deletion (Q6 evidence).

## 6. Security checklist (adapted from Mint REPLICATION.md §8, O-10)

Mint's checklist is about `@remote` parameters. Maple's first networked
surface is `emit … to` audiences plus client-sent payloads; the checklist is
adapted property-by-property:

| # | Property (Mint §8) | Maple adaptation | Holds how |
|---|---|---|---|
| 1 | server never trusts client values | a client-sent `EntityId` is **never trusted** (O-10) | generated receive code runs **before user code**: (a) existence via generation-aware `world:contains` — **never `exists`** (Q7: stale set aliases recycled entity); (b) later, sender-visibility ("may this sender see/use this id") when worlds share an id space; parameters validated like Mint §4 (types, bounds, `hasExactFields`) |
| 2 | only compiler-generated names reach handlers | only channels present in the allow/deny config are registered | `net.deny`/default-deny removes the channel entirely (§4); unknown channel names are never read |
| 3 | a client cannot crash the server | same: validate, then `pcall`, before user code | `Net.handle` order (rate → validate → pcall, Mint §3) is kept verbatim; payload depth/size caps before iteration |
| 4 | rate limits per player per remote | unchanged — one token bucket per (channel, sender) | in-process, cleaned on leave (Mint's model; documented as a guard, not a guarantee) |
| 5 | server handler errors never return to the client | `emit`-driven handlers have no reply path at all; `request` returns `nil` on error | `pcall` result discarded; debug warn with one message + traceback (Mint D069 behaviour) |
| 6 | requests cannot leak partial values | same for `request`; snapshots are built fully before send | build-then-send, no streaming |

Plus Mint's standing limits that also apply here (§9a): validation is not
authorisation (handlers enforce game rules); no replay protection (an
idempotency key is the caller's job); no cross-channel ordering.

## 7. jecs facts this design depends on (all from the spike — ROUND0_SPIKE.md C)

| fact | where used |
|---|---|
| ids are numbers, registered per world in the same order (Q8) | snapshot id mapping: each side re-registers components in registry order; no id crosses the wire as a raw jecs id |
| `contains` is generation-aware; `exists` can alias a recycled entity (Q7) | **every** client-sent id check uses `contains` (checklist row 1) |
| `ChildOf` deletes children; `OnDeleteTarget` policies (Q6) | optional mirror cleanup (§5 option 2) |
| in-place mutation fires no `OnChange` (Q9) | receive path writes via `world:set` only |
| one hook per component per event (Q5) | replicated-field observers must use `world:changed` (multi-listener) — SPEC §9.1 |
| hooks run inside world operations (Q5/`how_to/110`) | receive handlers defer structural work to the schedule tick (D004 pattern) |
| dead ops are silent no-ops (Q8) | a stale/duplicate `Despawn` is harmless; idempotent by construction |

## 8. Open questions (for the owner / later rounds)

1. **Transport choice** — RemoteEvent (Mint's default), buffers, or both
   (inputs §5 open item). Nothing above depends on it.
2. **Id space across worlds** — O-10's second phase ("sender is allowed to
   see it") needs a shared id vocabulary; SPEC §11 defers id mapping across
   worlds. Until then only `contains`-style existence is checked.
3. **Mirror cleanup via jecs policies (§5 option 2)** — unverified; needs a
   prototype against two worlds before replacing explicit `Despawn`.
4. **`net.*` default direction policy** (§4) — fail-closed toward the server
   is proposed; owner may prefer explicit-only (no default).
5. **Snapshot granularity** — full root subtree per join vs dirty-field deltas
   (design assumes one initial full snapshot + deltas; delta coalescing is
   unspecified).

## 9. What would validate this design (later rounds, not now)

- a two-world Lune prototype: one transport-agnostic `Net` fake, a snapshot
  round-trip, a client-sent stale id rejected by `contains`;
- the adapted checklist rows as executable tests (each row above becomes a
  test once a transport exists);
- Mint's §11-style facade spike re-run for Maple's channel facades when the
  syntax is fixed.
