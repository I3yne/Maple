# GOLDEN_COVERAGE.md — golden coverage matrix (Round 0b B3a)

Maps the plan's **twelve features** (ROUND0_PLAN §M3) and the re-based spec's construct
groups to the golden directory that covers them. `MISSING` rows are filled by B3(c) in the
plan's priority order (cut from the end).

**Directory policy (B3b):** every existing directory matches at least one feature, so all
twelve were **kept**; no renames, no removals. New directories 13–20 fill the gaps. The
`nn-` prefix is the directory sequence, **not** the feature number — this table is the
mapping. Every `input.mple` is rewritten to the draft syntax (B3b); line numbers cited in
`expected.luau` orderKeys follow the rewritten inputs.

## The plan's twelve features

| # | Feature (ROUND0_PLAN M3) | Covered by | Status |
|---|---|---|---|
| 1 | world, component, tag, resource, generated registry | `13-registry` (new) | added B3c |
| 2 | entity creation (all forms), `set/add/remove/get/despawn`, default-world rewrite | `14-entity` (new) | added B3c |
| 3 | struct name check (compile-time; passing case here, diagnostic described) | `15-struct` (new) | added B3c |
| 4 | query: all operators, loops, `@cached`, named queries | `03-queries`, `04-exclusions`, `16-query-ops` (new) | complete B3c |
| 5 | `x -= v` rewrite on value components; table mutation; removal during iteration | `17-rewrites` (new) | added B3c |
| 6 | systems, `on <Phase>`, multi-phase schedule, one `schedule` per usable Q15 event (fake RunService), undeclared-phase diagnostic (described; passing case here), fixed timestep, enable/disable | `01-schedule`, `02-phases`, `07-fixed`, `09-side`, `20-q15-schedule` (new) | complete B3c |
| 7 | startup hooks and their file lists (draft §6.2) | `10-startup` | covered (rewritten B3b) |
| 8 | component hooks (`on add/remove/change`) and entity lifecycle hooks | `12-signal` (change), `18-hooks` (new: add/remove/construct/destroy) | complete B3c |
| 9 | `observe enter/leave` | `19-observe` (new) | added B3c |
| 10 | events (double buffer + cursors, O-08) **and signals (immediate)** | `11-events` (events); signals: **deferred** — `signal` keyword lands Round 1 (D024), N9 pending | events covered; signals deferred (listed) |
| 11 | relationships (`relation`, `@exclusive`, pairs in queries/entity bodies) | `08-exclusivity` (exclusive) + `21-relations` (new: pairs in bodies/queries, valued relation) | complete B3c |
| 12 | `@collection` and Instance binding (fake CollectionService, hand-made fixture) | `05-collection`, `06-instance` | covered (rewritten B3b) |

**Acceptance:** no `MISSING` for features 1–8 ✓ (after B3c). Feature 10's signals sub-part
is the only cut: reason = D024/N9 (keyword implemented Round 1 with Mint's module; the
golden would pin a surface that no runtime backs yet). Feature 11 gets an extra directory
because `08-exclusivity` alone does not cover pairs-in-queries/valued relations.

## Re-based spec construct groups

| Spec construct (SPEC.md) | Golden dir |
|---|---|
| §1.1 file kinds / sides (D025) | `09-side` |
| §1.3 comma rule | `14-entity` (one-line vs multi-line bodies), `16-query-ops` |
| §1.4 line correspondence (O-12) | **every golden with user logic** — harness `checkLines` (B3d) |
| §1.2 default-world rewrite (O-02) | `14-entity` |
| §2.1 `@world` file / registry (Q8) | `13-registry` |
| §2.2 components/tags/resources (O-06) | `13-registry` |
| §2.3 struct templates (O-01/D008) | `15-struct` |
| §2.4 relations declarations (O-14d) | `21-relations` |
| §2.5 entity creation/composition/despawn | `14-entity` |
| §3 value rewrites (O-03), in-place warning (D023), iteration safety (Q12/D004) | `17-rewrites` |
| §4 queries (O-14a markers, @cached Q3, named) | `03-queries`, `04-exclusions`, `16-query-ops` |
| §5 relationship usage (Q6 pairs, `_` wildcard) | `21-relations`, `08-exclusivity` |
| §6.1 handlers / no built-ins (O-05) | `01-schedule`, `02-phases` |
| §6.2 `schedule <Event> {…}`, home schedule, enable/disable, fixed, startup lists (D028), Q15 coverage/sides (D006/O-14c) | `01-schedule`, `02-phases`, `07-fixed`, `09-side`, `10-startup`, `20-q15-schedule` |
| §7.1 hooks, multi-hooks (O-14f), `(e,new)` (D021), construct/destroy scope (D022), phase-state hooks | `12-signal`, `18-hooks` |
| §7.2 `observe` (Q9) | `19-observe` |
| §7.3 events/buffers (O-08), no plain audiences (O-14b) | `11-events` |
| §7.4 `signal` (D024) | deferred (feature 10 row) |
| §8.1 `@linked` lifecycle | `06-instance` (adopt path; full Destroy-lifecycle needs Studio — owner check) |
| §8.2 `@collection` lookup-or-create (O-07/D010) + removal semantics (O-18/D034: untag removes the same-name tag comp, destroy despawns) | `05-collection`, `06-instance` |
| §8.3 `service` statements (D027) | described in CODEGEN_NOTES (no runtime behaviour to assert headless; not a plan feature) |
| §9 replication (`@replicated`, `net.allow`, `@remote`) | design-only (REPLICATION_DESIGN.md) — **no golden** (no code this round, plan §7 deferred) |
| §11 multi-world (D020) | negative semantics described in CODEGEN_NOTES; no golden (deferred) |

## Cut / deferred (with reasons)

| item | reason |
|---|---|
| feature 10 "signals (immediate)" golden | D024: `signal` keyword implemented Round 1 with Mint's module; N9 (owner) decides timing — a golden now would pin an unbuilt surface |
| replication goldens | plan §7: replication code is deferred; REPLICATION_DESIGN.md is the deliverable |
| multi-world goldens | inputs §5 deferred; D020 makes non-default worlds a compile error |
| `service` golden | no headless behaviour to assert (service seam is exercised by fake-RunService goldens already) |
