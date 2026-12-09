# Round 0 plan: Maple foundation

Maple is a new project derived from Mint: a source-to-source compiler from `.mple` files (Luau plus ECS syntax) to readable Luau that runs on the **jecs** ECS library. This round lays the ground for the compiler in Round 1. It **does not write the compiler**. It produces evidence (spike), a map of what Mint offers (audit), a consolidated spec, hand-written target output ("golden") that is proven to run, a small runtime prototype for the things jecs lacks, and the project files that keep the agent's memory in the repo.

The imported Mint code keeps working and is **not changed** in this round (except adding the new Maple files and extending the gate).

## 1. Read first (in this order)

1. `docs/maple/AGENT_WORKFLOW.md` (the method and the rules)
2. `docs/maple/ROUND0_INPUTS.md` (owner decisions, proposals, facts)
3. `docs/maple/SPEC_DRAFT_v1.md` (the draft spec; unverified; never edit it)
4. `docs/maple/MINT_SNAPSHOT.md` (which Mint commit was imported)
5. Mint's own documents, which the owner placed under `docs/MINT/` (owner's statement: verify the real layout in M0 and record it): `ARCHITECTURE.md`, `DECISIONS.md`, `PROGRESS.md`, `STUDIO_TODO.md`, `LANGUAGE.md`, `REPLICATION.md`, `ERRORS.md`, and Mint's README wherever it is.

**Naming rule for this repo:** everything under `docs/MINT/` (and any other document that came with the import) is **Mint's** and read-only reference in this round (cite its decisions as "Mint D048", never as a Maple decision). Maple's working files live in **`docs/maple/`**: `PROGRESS.md`, `DECISIONS.md` (numbers `D001...` are Maple's), `BACKLOG.md`, `OWNER_CHECKS.md`, `ROUND0_*.md`. New code lives in a new top-level directory **`maple/`** (`maple/spike/`, `maple/golden/`, `maple/runtime/`), never inside Mint's `runtime/` or `crates/`.

## 2. Honesty rule and facts the round depends on

Say what is known, label what is only possible. Nothing about jecs, Luau, Roblox, Wally, Lune, Rojo or luau-lsp comes from memory: it comes from the vendored source, the official docs, or a run in the sandbox; otherwise write **unverified**. The draft spec is a set of claims, not facts. Where a spike result contradicts the draft or this plan, **the spike wins**; log the change.

## 3. Starting evidence

- Owner decisions, proposals and open items: `ROUND0_INPUTS.md`.
- The owner's wish: finish the whole round, test once. Skip what is blocked, keep going.
- Unknown on purpose (M0 must find out): what the agent's sandbox has installed, which hosts it can reach, whether the imported Mint gate passes in it, what `vendor/jecs` really is.

## 4. Hard rules

1. **Branch and PR:** new branch from the latest `main` (name it `round0-foundation`), open the PR **early** (after the first push) and check CI after each push. Do not merge. Do not touch `main`. Do not delete branches.
2. **Do not stop** between milestones. Do not end with an offer to continue. Decide small design details yourself, record them in `docs/maple/DECISIONS.md` with the reason. Ask the owner only if a choice would break existing behaviour or contradict an owner decision in `ROUND0_INPUTS.md`.
3. **Save progress constantly** (the owner's tool-call limit makes you stop at random points and the owner then types "continue"): after **every sub-step** (one spike question answered, one table finished, one golden feature working, one runtime module done) update the **Resume point** at the top of `docs/maple/PROGRESS.md` (branch, last commit, current milestone, the exact next step, anything half-done, skipped items), **commit and push**. Write results into the spike/audit/spec files as you go, not at the end. A new chat must be able to resume from `PROGRESS.md` alone.
4. **Skip, log, continue:** if something cannot be done (needs Roblox Studio, a blocked host, a missing tool, a decision only the owner can make), write it in `PROGRESS.md` under "Skipped" with the reason, add it to `OWNER_CHECKS.md` or `BACKLOG.md`, and go on with the next item that can be done.
5. **Mint is untouched:** the imported Mint gate must give the same result at the end as at the start of M0 (record both). Do not edit `vendor/jecs`, `vendor/trove`, `vendor/signalplus`. Do not edit `docs/maple/SPEC_DRAFT_v1.md`.
6. **Gate:** one script, `scripts/check-all.sh` (it exists from Mint). Extend it with the new Maple checks (golden tests, runtime tests, generated-file freshness if any) and one mutation self-test per new check (a check must be shown able to fail). Run `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` per milestone; report the exit code and a grep of failures. Scripts that run a built program use the binary built from this tree.
7. **Red first** for runtime code: a failing test, then the code. Golden tests must be shown to fail when the expected behaviour is altered.
8. **Accepted red CI jobs: none.** The imported workflows come from another repository and some jobs may fail only because of the new repository's settings (for example a Pages deploy job). If so, list the job and the reason in M0, change the workflow only as little as needed, log it in `DECISIONS.md`, and report it in the closeout as "environment". Anything else red is yours to fix or report.
9. **Scope:** only this plan. Ideas outside it go to `docs/maple/BACKLOG.md`.
10. **Docs stay true:** every sentence you write about behaviour must be backed by a run or a source reference; label the rest.
11. **Report anything you discarded or overwrote** if the workspace was inconsistent; never use destructive shortcuts silently.

## 5. Milestones (in this order)

### M0. Spike and inventory → `docs/maple/ROUND0_SPIKE.md`, `maple/spike/`

Each finding in the format of workflow section 3.3 (claim, evidence = command and output or file and line, classification, covering test where one exists). Write each finding as soon as you have it.

**A. Environment.** Installed tools and versions (rust/cargo, lune, luau-lsp, rojo, wally, node, anything else the gate uses) against Mint's pinned versions; which hosts are reachable from the sandbox. Run the **imported Mint gate unchanged** and record EXIT and every failure (this is the baseline; failures are findings, not tasks, unless they are caused by the import). List the imported CI workflows: file, jobs (exact names), triggers.

**B. Vendored libraries.** What is in `vendor/jecs/` (layout, entry module, version recorded by the owner, the `LICENSE` file's actual license: sources disagree, read the file). Whether it loads and runs in Lune. Which of `vendor/trove`, `vendor/signalplus` Mint's runtime uses and where. If `vendor/jecs/` is missing: say so, try the sandbox's reachable sources, and mark any copy "not from Wally, sandbox fallback".

**C. jecs questions.** Answer each by a small Lune script in `maple/spike/` (or by file and line of the vendored source). Record the exact API names found.
- Q1 Is `EntityId` a plain number? Anything else a Maple compiler must know about its type?
- Q2 Query protocol: how to iterate; does the iterator return the **stored table** (so `pos.x += ...` mutates the stored value) or a copy?
- Q3 Does `cached` exist; what are its rules (when is it safe to create, when is it invalidated)?
- Q4 Query modifiers: with, without, optional terms; is there anything like read-only? (If not, read-only is a compile-time concept only.)
- Q5 Component hooks (added, changed, removed): names, signatures, ordering, tags too. **Does mutating a table component's field in place fire the changed hook?** Does only an explicit `set` fire it?
- Q6 Pairs and relationships: `pair`, wildcard, built-in relations, cleanup traits, is there anything exclusive, what happens to pairs when a target is deleted.
- Q7 Entity lifetime: recycling and generations, "does this entity exist" API, deleting entities that have relationships.
- Q8 Component and tag creation: ids and their order; the docs say ids must be registered in the same order in every world; how a registry file can fix them.
- Q9 Does jecs have a multi-term observer (a query's enter/leave)? If not, what is the cheapest **correct** way to build one on hooks (describe, prototype in M4).
- Q10 Is a table passed to `set` stored by reference; does `get` return the same reference?
- Q11 How to store a singleton (resource) per world.
- Q12 Is it safe to `set`/`add`/`remove`/delete the current entity or others **while iterating a query**? (The draft does `e.remove(Burning)` inside a loop.) Exact behaviour, including deferred operations if any.
- Q13 Luau type story: how jecs types its API; does generated `--!strict` code that uses it analyze cleanly with the pinned luau-lsp (if it runs in the sandbox)?
- Q14 Anything else a compiler author must know that the questions above missed.
- Q15 **RunService completeness and what Mint already knows.** Do it in this order and keep the three results apart. (a) **Survey Mint first:** which RunService events and frame-handler kinds Mint's compiler, scheduler and runtime support (`runtime/`, `crates/*/src`, generated Roblox data under `data/`, `plugins/`), which of them have tests (`tests/`, `bench/`, `spikes/`, `examples/`), what Mint's `DECISIONS.md`, `PROGRESS.md`, `STUDIO_TODO.md`, `ERRORS.md` and the site's verification page say about them (decisions, measured results, limits, verified in Studio or only in Lune; cite file and line, and quote decision numbers as "Mint Dnnn"), and everything else related to frame scheduling, side (server/client) handling and timing that a Maple `schedule` could reuse or must avoid. (b) **Official documentation:** every event of `RunService` that exists today, from the official Roblox documentation (if the sandbox cannot reach it, say so and mark this part "official list not verified"): name, side (server, client, both), the arguments it passes (is there a delta time), deprecated or not, and any related non-event scheduling API (for example one with a priority number) that a `schedule` should or should not map to. (c) **Reconciliation table:** one row per event: in Mint? tested? verified in Studio? in the official docs? deprecated? usable as a Maple `schedule` target (yes / no / needs decision, with the reason). This table decides the `schedule` syntax: Maple's `schedule` must be able to name **all** usable events, and a phase on an event that does not exist on the file's side is a compile-time diagnostic.

**D. Mint facts for reuse.** How Mint's scheduler dispatches frame handlers and startup phases, how its project index and bootstrap scripts are produced (file references). Count of hard-coded `.mint`, `mint`, `MINT` occurrences by area (scope information for a later rename; counts only, no renaming).

**Acceptance:** every question in A to D (Q1 to Q15) has a finding with evidence or an explicit "could not be answered here: reason"; the baseline gate result is recorded; every finding is classified.

### M1. Mint audit → `docs/maple/MINT_AUDIT.md`

A table with one row per top-level directory, per crate module (files under `crates/*/src`), per script, per document group, and per runtime module: purpose, **classification** (`keep as is` / `adapt` / `replace` / `remove later` / `unknown`), coupling to OOP concepts (class, System, component object, inheritance, owned objects, interface) with grep evidence, Mint's own verification status for it (Studio / Lune only / none, citing Mint's docs), a size estimate **labelled as an estimate**. Then: the compiler pipeline stages in order (parse, skeleton, codegen, plugins, project index, runtime assets) with the place where a new front end plugs in; which Mint tests encode OOP semantics (will be deleted in Round 1) and which are generic (keep); the plugin system explained from the code; a proposed **cut list** and **Round 1 start list**.

**Acceptance:** every top-level directory and every file under `crates/*/src` appears in the table; every classification has a file reference; the three lists exist.

### M2. Working spec → `docs/maple/SPEC.md`

Build `SPEC.md` from `SPEC_DRAFT_v1.md`, `ROUND0_INPUTS.md` and the spike results (the draft stays untouched). It must contain:
- The whole language in the draft's structure, with the owner decisions O-01 to O-11 applied.
- A **grammar sketch** (EBNF or equivalent) for every Maple-specific construct: files kinds (`@world`, `@schedule`), declarations, attributes (inline and own-line), brace bodies with the comma rule, entity bodies, query bodies and terms, relationships, hooks, observe, events, `emit ... to/except`, services. Include the lexing rule for query terms.
- A **claims table**: every statement in the draft about jecs/Roblox/Luau tagged `verified (finding id)`, `contradicted (finding id)` or `unverified`. Contradictions get a corrected design.
- A table of **decisions you took** (each also in `DECISIONS.md`): at least these topics: struct/entity name matching (O-01), world inference and default fallback (O-02), rewrite of `x op= v` to `set` and which components it applies to (O-03), what happens with in-place table mutation and `on change` hooks (from Q5), iteration safety (from Q12), query-term lexing (O-04), `resource` declaration/creation/read forms (O-06), the built-in Instance component name and `@linked` versus `@collection` roles (O-07), phases are user-declared only and an undeclared phase is an error (O-05), no promised order inside a phase and how the implementation stays reproducible (O-05), event buffering (O-08), `schedule` coverage of every RunService event and side validation (Q15), packages are plain Luau only (O-09), file kinds and the generated registry layout, entry points per side, error and warning behaviour for each rewrite that is not obviously safe.
- A **"Needs owner decision"** list: only real design forks, each with options, a recommendation and a downside. Do not stop for them; build on your recommendation provisionally.
- A short **"multi-world (deferred)"** section: what the syntax keeps free, what the design needs later.

**Acceptance:** each of O-01..O-11 has a visible status in the spec; every jecs claim is tagged; `git diff` of `SPEC_DRAFT_v1.md` is empty; the grammar sketch covers every example in the draft (list any example it cannot parse and why).

### M3. Golden output → `maple/golden/`, `docs/maple/CODEGEN_NOTES.md`

For each feature below one directory `maple/golden/<nn>-<name>/` with `input.mple` (hand-written in the SPEC syntax, header comment "hand-written, not compiled"), `expected.luau` (hand-written, **readable** Luau as the compiler should emit it, using `vendor/jecs` and the Maple runtime from M4) and `test.luau` (a Lune test that runs the expected output and asserts behaviour). Order of features (cut from the end):
1. world, component, tag, resource, generated registry
2. entity creation (all forms), `set` / `add` / `remove` / `get` / `despawn`, default-world rewrite
3. struct name check (a compile-time rule: describe the diagnostic in `CODEGEN_NOTES.md`; the golden shows a passing case)
4. query: all operators, in loops, `@cached`, named queries
5. rewrite of `x -= v` on value components to `set`; table-component mutation; removal during iteration
6. systems, `on <Phase>`, schedule with several user-declared phases, one schedule per RunService event of Q15 (against a fake RunService in Lune), the diagnostic for an undeclared phase (described; the golden shows a passing case), fixed timestep, enable/disable
7. startup hooks and their file lists (as in the draft)
8. component hooks (`on add/remove/change`) and entity lifecycle hooks
9. `observe enter/leave`
10. events (double buffer with cursors, O-08) and signals (immediate)
11. relationships (`relation`, `@exclusive`, pairs in queries and entity bodies)
12. `@collection` and Instance binding with a **fake** CollectionService (labelled hand-made fixture)

`CODEGEN_NOTES.md`: per construct, the rewrite rule, why the output looks as it does, what the compiler must know at compile time (for example the world of `e`), readability criteria, and where the output could be ambiguous.

**Acceptance:** the golden tests run headless in Lune from `scripts/check-all.sh`; each has a mutation self-test (altering `expected.luau` behaviour makes the test fail); if luau-lsp runs in the sandbox, each `expected.luau` analyzes under `--!strict` or the exact reason it cannot is recorded.

### M4. Runtime prototype → `maple/runtime/`, `docs/maple/REPLICATION_DESIGN.md`

Luau modules that the golden output needs and jecs lacks (confirm each lack from M0 before writing it): scheduler (user-declared phases on **every** RunService event of Q15 with side checks, enable/disable, fixed timestep with a cap on catch-up steps, startup phases with file lists, a reproducible but unpromised order inside a phase (O-05)), multi-term observer (enter/leave) if Q9 says jecs lacks it, event buffers with cursors (O-08), exclusive-relation helper if Q6 says jecs lacks it, Instance binding and lookup-or-create for `@collection`/`@linked` (O-07) against fake Roblox services, and the integration of Mint's signal runtime (SignalPlus) if it fits. Each module has Lune tests written red first and listed in the gate.

`REPLICATION_DESIGN.md` is **design only**: how `@replicated` filtering, `net.allow`/`net.deny`, initial snapshots and cleanup could work on jecs given the spike's facts; validation of client-sent `EntityId` (O-10) with the adapted checklist from Mint's `REPLICATION.md` (under `docs/MINT/`); transport-agnostic interface; what jecs facts it depends on; open questions. No replication code.

**Acceptance:** runtime tests pass in the gate; golden `expected.luau` files require the real modules; every runtime module states the M0 finding that justifies it.

### M5. Rename inventory → `docs/maple/RENAME_PLAN.md` (no renaming done)

Every place that must change for `.mint`→`.mple`, `mint`→`maple`, diagnostic code prefix, config file name, directory names (`tree-sitter-mint`, `crates/mint-*`, `zed`, `extension`, site), with counts, risks, the order to do it, and what tests pin names. Propose names; log them as provisional decisions.

**Acceptance:** counts come from real greps; each area has a risk note.

### M6. Closeout housekeeping

`THIRD_PARTY_NOTICES.md` gets an entry for jecs following the vendored `LICENSE` file (and keeps Mint's entries for what remains). `docs/maple/BACKLOG.md` holds everything deferred or found (each with its source). `docs/maple/OWNER_CHECKS.md` has the checks below with IDs. `docs/maple/PROGRESS.md` has the final status table, CI record and closeout.

## 6. Priority and what to cut first

Never cut: M0, M2. Next: M3 features 1 to 8 and the matching M4 modules, then M1. Cut first, in this order: M5, M3 feature 12 and the Instance binding, M3 features 11 to 9, M4 SignalPlus integration. Whatever is cut is listed in the closeout with the reason.

## 7. Deferred (not in this round)

The compiler itself: parser, codegen, `maple` CLI. Editor tooling (LSP, tree-sitter, Zed, VS Code), the docs site, executing the rename, multi-world implementation, replication and remote implementation, the transport choice, running anything in Roblox Studio, selecting Mint lints. Not a goal at all: Maple libraries that ship components (O-09; only plain Luau packages are supported).

## 8. Owner checks (what only the owner can verify)

Write these into `docs/maple/OWNER_CHECKS.md` with exact commands (anything that writes runs in `cd (mktemp -d)`):
- **R0-01** Run the gate on the owner's machine after nothing else is changed: `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"`, report the exit code and `grep -nE 'FAIL|fail' /tmp/gate.log | head`.
- **R0-02** Check that `vendor/jecs` is the same as the owner's Wally install (version and files) and read the license named in `THIRD_PARTY_NOTICES.md` against the real `LICENSE` file.
- **R0-03** Read `docs/maple/SPEC.md`, and answer its "Needs owner decision" list.
- **R0-04** Read three `expected.luau` files (the agent names the most important ones: query loop, hooks, schedule) and judge: is this the Luau you want the compiler to emit?
- **R0-05** Skim `MINT_AUDIT.md`: disagree with any classification? Anything to keep that is marked remove?
- **R0-06** If Lune is installed locally: the command that runs only the golden tests.
- **R0-07** Compare the reconciliation table of M0 Q15 with the Roblox documentation yourself (especially if the agent marked the official list "not verified"): any missing or wrong event?

No Roblox Studio check is needed in this round.

## 9. Process and closeout

Final message uses the closeout template in workflow section 7: status table per milestone (commit, decision number, proof with gate log name and EXIT), what changed with counts (spike questions answered N of 14, files audited N of N, golden features passing N of 12, runtime tests N, mutation tests N), exit codes or interfaces changed (should say "none"), **not verified here** and **skipped / cut** with reasons, real CI state of the final commit per job, owner checks R0-01 to R0-07, genuine questions (or "none"). Also list everything you decided yourself that the owner may want to overrule (pointers into `DECISIONS.md`).
