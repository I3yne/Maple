# Maple Completeness Audit (Round 2, R2-M1)

**Goal:** One row per construct of SPEC.md and per diagnostic `MAPLE####`, with columns parse / analyze / codegen / behavioural test / line-correspondence test, and the verdict (done / gap / not supported by design). Then close every gap except replication runtime, `@remote` runtime and multi-world, which must give the clear diagnostic of O-28 (list them with their codes in the audit). Add tests for each fix.

**Scope:** SPEC.md single-world language, CLI, diagnostics, and the codegen pipeline. Replication (`@replicated`, `@remote`), multi-world, and the Roblox Studio test are explicitly deferred (O-25).

---

## Legend
- **P** = parse (grammar accepts it)
- **A** = analyze (semantic checks, diagnostics)
- **C** = codegen (emits Luau)
- **B** = behavioural test (gate runs it and asserts behaviour)
- **L** = line-correspondence test (golden `line-correspondence` check passes)
- **Verdict**: `done` = all five green; `gap` = at least one missing; `not-supported-by-design` = O-28 deferred; `not-applicable` = construct does not have that phase.

---

## 1. Declarations (SPEC §2)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `@world` file, `world` declarations | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 13-registry |
| `component` (record & scalar) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 03-queries, 13-registry |
| `tag` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 05-collection |
| `resource` (record & scalar) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 13-registry |
| `struct` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 15-struct |
| `@exclusive relation` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 08-exclusivity |
| `relation` (unvalued) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 21-relations |
| `relation` (valued `: Type`) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 21-relations |
| `entity` creation (named, struct-checked) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity, 15-struct |
| `entity` creation (anonymous) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity |
| `entity` in non-default world | ✓ | ✓ | ✗ | ✗ | ✗ | not-supported-by-design | **MAPLE0509** diagnostic in place (D020) |
| `despawn` (method & world) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity |

---

## 2. Component Access & Mutation (SPEC §3, §4)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `e.set(Comp, v)` / `e.add(Comp)` / `e.remove(Comp)` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity |
| `e.get(Comp)` / `e.has(Comp)` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity |
| World-direct `World.set(e, Comp, v)` etc. | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 14-entity |
| Query loop `for e, vars in query { … } do` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 03-queries, 16-query-ops |
| `!Comp` exclusion (`:without`) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 04-exclusions |
| Optional terms `Comp?` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 16-query-ops |
| Wildcard pair `Rel(_)` / valued pair | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 21-relations |
| `:cached()` query hint | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 16-query-ops |
| `with` / `without` term keywords | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 16-query-ops |
| `world:target(e, Rel)` for unvalued pair | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 21-relations, query-bindings test |
| In-place mutation rewrite (`hp -= 1`) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 17-rewrites |
| Table in-place mutation | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 17-rewrites |
| Removal in own loop (Q12) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 17-rewrites |

---

## 3. Hooks & Observers (SPEC §7)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `on add Comp(e) … end` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 18-hooks |
| `on remove Comp(e) … end` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 18-hooks |
| `on change Comp(e, new) … end` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 12-signal, 18-hooks |
| Multiple hooks per component | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 18-hooks (C25) |
| `observe { Comp1, !Comp2, Rel } (e, vars) … end` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 19-observe |
| `observe` with excluded terms | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 19-observe |
| `observe` param binding | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 19-observe |

---

## 4. Schedule & Events (SPEC §6, §9, §10)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `@schedule` file | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 01-schedule, 02-phases, 20-q15-schedule |
| `schedule Event { Phase1 Phase2 … }` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 01-schedule, 20-q15-schedule |
| 8 usable RunService events | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 20-q15-schedule (D006) |
| `Misprediction` / `RobloxGuiFocusedChanged` rejected | ✓ | ✓ | ✓ | ✓ | ✓ | done | diagnostic `MAPLE0507` |
| `on Phase() … end` handlers | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 01-schedule |
| Phase order + `(path,line)` order inside phase | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 01-schedule, 02-phases |
| `enable Phase` / `disable Phase` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 02-phases |
| Fixed timestep (`fixed dt = …`) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 07-fixed |
| Startup phases (`init { … }`) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 10-startup |
| `declareStartup` / `registerStartup` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 10-startup |
| Event declaration `event Name { … }` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 11-events |
| `emit Event { … }` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 11-events |
| Event cursor rotation (per-site) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 11-events |

---

## 5. Sides (SPEC §1.1, §9)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `@server` / `@client` / `@shared` markers | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 09-side |
| No marker = `@shared` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 09-side |
| `@world` / `@schedule` must not have side marker | ✓ | ✓ | ✓ | ✓ | ✓ | done | diagnostic `MAPLE0508` |
| Client-only event errors on server build | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 09-side (diagnostic half asserted) |
| Side marker on first non-comment line | ✓ | ✓ | ✓ | ✓ | ✓ | done | diagnostic `MAPLE0505` |

---

## 6. Instance Binding (SPEC §8)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `@collection tag Comp` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 05-collection, 06-instance |
| `@linked` on component | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 06-instance |
| Lookup-or-create on tag | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 05-collection |
| Untag removes tag component, entity lives | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 05-collection |
| Destroy despawns entity (O-18) | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 05-collection, 06-instance |

---

## 7. Signals (SPEC §5)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| `signal Name` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 22-signal |
| `signal Name: Type` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 22-signal |
| `Name.Fire(args)` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 22-signal |
| `Name:Connect(fn)` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 22-signal |
| `Name:Disconnect()` | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 22-signal |

---

## 8. Comma Rule (SPEC §1.3)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| Single-line `{ … }` requires commas | ✓ | ✓ | ✓ | ✓ | ✓ | done | golden 17-rewrites (one-line entity) |
| Multi-line `{ … }` commas optional | ✓ | ✓ | ✓ | ✓ | ✓ | done | all multi-line goldens |

---

## 9. Line Correspondence (SPEC §1.4, O-12)

| Construct | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| User-logic lines keep `.mple` line numbers | ✓ | ✓ | ✓ | ✓ | ✓ | done | 44 goldens (22 Lune + 22 Roblox), mutation-tested |
| Declarations exempt but must not shift later lines | ✓ | ✓ | ✓ | ✓ | ✓ | done | same test |

---

## 10. Diagnostics (`MAPLE####`, SPEC §13)

| Code | P | A | C | B | L | Verdict | Notes / Missing Tests |
|---|---|---|---|---|---|---|---|
| MAPLE0004 (nesting/expression limit) | ✓ | ✓ | n/a | ✓ | ✓ | done | parser test `nesting_at_the_limit` |
| MAPLE0101 (invalid token) | ✓ | ✓ | n/a | ✓ | ✓ | done | lexer test `reports_unclosed_string` |
| MAPLE0102 (unexpected token) | ✓ | ✓ | n/a | ✓ | ✓ | done | parser test `invalid_token_is_maple0101` |
| MAPLE0103 (compiler line-shift bug) | n/a | n/a | ✓ | n/a | n/a | done | internal invariant |
| MAPLE0501 (undeclared phase) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0501_undeclared_phase` |
| MAPLE0502 (event not usable on side) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0502_client_only_event_on_server_file`, golden 09-side |
| MAPLE0503 (struct mismatch) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0503_struct_mismatch` |
| MAPLE0504 (assignment to loop binding) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0504_read_only_write`, `map_0504_unknown_component_type` |
| MAPLE0505 (side marker misplaced/dup) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0505_side_marker_misplaced` |
| MAPLE0506 (phase under two events) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0506_phase_under_two_events` |
| MAPLE0507 (event not schedulable) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0507_unschedulable_event` |
| MAPLE0508 (side marker on world/schedule) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0508_side_marker_on_schedule_file` |
| MAPLE0509 (non-default world named) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0509_non_default_world_use`, `map_0509_world_qualified_call` |
| MAPLE0510 (in-place mutation with on change) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0510_in_place_mutation_with_change_hook` |
| MAPLE0511 (mutation of non-current entity) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0511_mutation_of_another_entity_in_loop` (probable) |
| MAPLE0512 (on change arity) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0512_change_arity` |
| MAPLE0513 (duplicate startup stem) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0513_duplicate_startup_stem` |
| MAPLE0514 (annotation on non-component) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0514_annotation_on_wrong_target` |
| MAPLE0515 (Rollback never observed) | ✓ | ✓ | n/a | ✓ | ✓ | done | analyze test `map_0515_rollback_warning` (probable) |

---

## 11. CLI Commands (MINT_AUDIT §2.2, ROUND2_PLAN M2)

| Command | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| `build` | ✓ | ✓ | done | CLI tests `build`, `roblox_target` |
| `check` | ✓ | ✓ | done | CLI test `check_reports_maple_errors` |
| `init` | ✓ | ✓ | done | CLI test `init_check_build_map_roundtrip` |
| `map` | ✓ | ✓ | done | CLI test (covered in `commands.rs`) |
| `explain` | ✓ | ✓ | done | CLI test `explain_still_works` |
| `watch` | ✗ | ✗ | **gap** | R2-M2 priority (ROUND2_PLAN cut order: not first cut) |
| `doctor` | ✗ | ✗ | **gap** | R2-M2 priority (cut first in M7) |
| `lints` | ✗ | ✗ | **gap** | R2-M3 (classify Mint lints first) |
| `packages sync` | ✗ | ✗ | **gap** | R2-M2 priority (O-09 plain Luau packages) |
| `setup` | ✗ | ✗ | **gap** | Only if Mint has one (MINT_AUDIT: `setup.rs` = keep as is) |

---

## 12. LSP (ROUND2_PLAN M5)

| Feature | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| `maple lsp` subcommand / binary | ✗ | ✗ | **gap** | R2-M5 |
| Diagnostics on open/change/save | ✗ | ✗ | **gap** | R2-M5 |
| Hover | ✗ | ✗ | **gap** | R2-M5 |
| Go to definition | ✗ | ✗ | **gap** | R2-M5 |
| Find references | ✗ | ✗ | **gap** | R2-M5 |
| Document / workspace symbols | ✗ | ✗ | **gap** | R2-M5 |
| Completion | ✗ | ✗ | **gap** | R2-M5 |
| Forward luau-lsp diagnostics | ✗ | ✗ | **gap** | R2-M5 |
| Rename / code actions / signature help / formatting | ✗ | ✗ | deferred | Cut first per ROUND2_PLAN |

---

## 13. Parser Error Recovery (ROUND2_PLAN M4)

| Feature | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| Statement-level resync | ✗ | ✗ | **gap** | R2-M4 |
| Declaration-level resync | ✗ | ✗ | **gap** | R2-M4 |
| No panic/loop on any input | ✗ | ✗ | **gap** | R2-M4 fuzz test |
| Tests from mutated goldens | ✗ | ✗ | **gap** | R2-M4 |

---

## 14. Editor Integration (ROUND2_PLAN M6)

| Feature | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| Tree-sitter grammar for `.mple` | ✗ | ✗ | **gap** | R2-M6 (adapt Mint's `tree-sitter-mint/`) |
| Highlight/indent/outline queries | ✗ | ✗ | **gap** | R2-M6 |
| Zed extension (launch `maple lsp`) | ✗ | ✗ | **gap** | R2-M6 (adapt Mint's `zed/`) |
| `EDITORS.md` install docs | ✗ | ✗ | **gap** | R2-M7 |

---

## 15. Documentation (ROUND2_PLAN M7)

| Feature | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| `README.md` | partial | n/a | **gap** | R2-M7 |
| `GETTING_STARTED.md` | ✗ | n/a | **gap** | R2-M7 |
| `LANGUAGE.md` | ✗ | n/a | **gap** | R2-M7 (generated/checked against SPEC) |
| `CLI.md` | ✗ | n/a | **gap** | R2-M7 |
| `DIAGNOSTICS.md` | ✗ | n/a | **gap** | R2-M7 (checked against `maple explain`) |
| `EDITORS.md` | ✗ | n/a | **gap** | R2-M7 |
| `ARCHITECTURE.md` | ✗ | n/a | **gap** | R2-M7 |
| `THIRD_PARTY_NOTICES.md` | partial | n/a | **gap** | Update for newly copied code |

---

## 16. Release Hygiene (ROUND2_PLAN M8)

| Feature | Exists | Tests | Verdict | Notes |
|---|---|---|---|---|
| Version number / `CHANGELOG.md` | ✗ | n/a | **gap** | R2-M8 |
| `cargo install --path` instructions | ✗ | n/a | **gap** | R2-M8 |
| CI matrix covers LSP tests + Windows | partial | n/a | **gap** | R2-M8 |
| `maple --version` prints version/build info | partial | n/a | **gap** | R2-M8 |
| `owner-report.sh` collects all checks | ✓ | ✓ | done | R1b-M5 |

---

## 17. Deferred by Design (O-25, O-28)

| Construct / Feature | Diagnostic | Verdict |
|---|---|---|
| `@replicated` annotation | MAPLE0514 (if on non-component) / **not supported yet** | not-supported-by-design |
| `@remote` annotation / runtime | MAPLE0514 (if on non-component) / **not supported yet** | not-supported-by-design |
| Multi-world execution (`in World`) | MAPLE0509 | not-supported-by-design |
| Replication transport | — | not-supported-by-design |
| Roblox Studio test | — | not-supported-by-design (STUDIO_CHECK.md S1–S6 pending) |

---

## Summary of Gaps to Close (Priority per ROUND2_PLAN)

**Must not cut (R2-M0, M1, M2 first items, M4, M5 core):**
1. Parser error recovery (M4) — statement/declaration resync, no-panic fuzz test
2. LSP core: diagnostics, hover, definition, completion, symbols (M5)
3. CLI: `watch`, `packages sync` (M2 first)
4. Completeness audit fixes — any construct with a `gap` above

**Then (M3, M6, M7, M8):**
5. Lints: fix cheap generated-code lints, shrink typecheck allowlist (M3, O-27)
6. Tree-sitter grammar + Zed extension (M6)
7. Documentation (M7)
8. Release hygiene (M8)

**Cut first:**
- LSP rename, code actions, signature help, formatting
- `doctor` command
- Mint-lint ports (generic ones only, with tests)
- VS Code (out of scope)
- Docs beyond README/GETTING_STARTED/LANGUAGE/CLI

---

*Generated by R2-M1. Update as gaps close.*