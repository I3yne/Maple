# Round 1 plan: the Maple compiler (single world)

Round 0 and 0b produced the evidence, the spec (`docs/maple/SPEC.md`), 21 hand-written golden pairs, a runtime prototype (`maple/runtime/`) and the gate. Round 1 builds the **compiler**: `.mple` source in, readable Luau out, for the whole single-world language of the spec, plus the CLI around it and a project the owner can run in Roblox Studio. Replication, multi-world, editor tooling and the docs site are not in this round.

Branch: a **new** branch `round1-compiler` from the latest `main` (the owner merges PR #1 first). Open the PR early, do not merge, do not touch `main`.

## 1. Read first (in this order)

1. `docs/maple/AGENT_WORKFLOW.md`, `docs/maple/ROUND0_PLAN.md` section 4 (hard rules, still valid except where section 3 below says otherwise)
2. `docs/maple/ROUND0_INPUTS.md` (**sections 8 and 9 are new**: O-12 to O-22, F-03, F-04)
3. `docs/maple/SPEC.md` (the contract), `docs/maple/SPEC_DRAFT_v2.md` (never edit), `docs/maple/SPEC_REBASE.md`
4. `docs/maple/DECISIONS.md` (the only trusted list of decisions), `docs/maple/ROUND0_SPIKE.md`, `docs/maple/MINT_AUDIT.md`, `docs/maple/CODEGEN_NOTES.md`, `docs/maple/RENAME_PLAN.md`
5. `maple/golden/` (21 directories), `maple/runtime/`, `docs/maple/BACKLOG.md`, `docs/maple/OWNER_CHECKS.md`

## 2. Starting evidence

- The Round 0b chat summary of decisions was wrong (ROUND0_INPUTS F-03): ids and contents did not match `DECISIONS.md`. Everything the owner sees about decisions must be generated from `DECISIONS.md` this round.
- The golden `expected.luau` files are **hand-written with test scaffolding** (`Gen.build(world, runService, opts)`, injected components, counters). A real compiler will not emit that. Round 1 must replace "compare with a hand-written file" by "compile the real `input.mple`, run the real output".
- Verified by the supervising chat from files: user-logic lines match the `.mple` line numbers in goldens 16, 18 and 20 (O-12 works as a hand-written rule); the scaffolding is packed on the lines before the first logic line, which makes some lines long.
- Known spec gaps: which query terms produce loop variables (O-21); `@collection` removal semantics (O-18); the golden 16 header promises read-only `-` and `with`/`without` keyword forms but its input uses only `!`, `&`, `+`, `@cached`.
- The Maple gate calls Mint's whole gate (slow); the owner decided to remove that (O-19).

## 3. Rules added or changed for this round

1. **Mint is a reference snapshot (O-19).** Do not edit files under `docs/MINT/`. Copy what is needed into Maple's tree and change the copy. The two earlier edits stay and stay logged.
2. **The Maple gate is fast and Maple-only.** `scripts/check-all.sh` stops calling Mint's gate. Add `scripts/check-mint.sh` (opt-in, the old full Mint gate). Tests of any Mint code you copy join the Maple gate.
3. **Decisions:** decide most things yourself (I-12, O-17). Every decision: what, why, alternatives, how to overrule, in `DECISIONS.md` with a **unique new number** (continue after the last number; never reuse an id or write "D017(0b)").
4. **Round summary is generated.** `docs/maple/ROUND_SUMMARY.md` is produced by a script `scripts/gen-round-summary.sh` (or equivalent) from `DECISIONS.md` plus an `importance:` and `changes-syntax:` line you add to each entry. A check in the gate fails if the summary mentions a decision id that does not exist or whose title differs. The chat message at the end only quotes that file.
5. Everything else of ROUND0_PLAN section 4 holds: save progress after every sub-step (resume point, commit, push), skip-log-continue, no facts from memory, red first for runtime and compiler behaviour, mutation self-test for every new check, real CI state per job, accepted red CI: none.

## 4. Milestones (in this order)

### R1-M0. Housekeeping
(a) Remove the Mint-gate call from `scripts/check-all.sh`; add `scripts/check-mint.sh`; measure and record the new gate time. (b) Write the summary generator and its check (rule 4); regenerate `ROUND_SUMMARY.md` from the real `DECISIONS.md` and show in `PROGRESS.md` how it differs from the wrong chat table. (c) Apply O-18 to SPEC section 8.2 and goldens 05/06; apply O-21 to SPEC section 4 (the binding rule, with a table of examples: required value, read-only, optional, wildcard pair, tag, with, without). (d) Add the owner decisions O-18 to O-22 to the places that cite them (SPEC section 15 status table). (e) Fix the golden 16 header or add the missing forms (`-T`, `read T`, `const T`, `with`, `without`, `?T`) in a new golden or in compiler tests.

### R1-M1. Compiler workspace
Create the Maple crates (names from O-13: `maple-core`, `maple-cli`; binary `maple`) by **copying** the parts of Mint's crates that `MINT_AUDIT.md` classifies `keep` or `adapt`, renamed (`MAPLE####` codes, `.mple`, `.maple.toml`). A root Cargo workspace; Mint's own workspace stays untouched and unbuilt in the default gate. First prove in a short spike that the sandbox can build the new workspace offline (Mint's D003 vendor approach; crates.io is unreachable) and record the result. `maple --version` and one CLI test run in the gate; CI builds it.

### R1-M2. Front end
Lexer and parser for the complete grammar of SPEC section 16: file kinds and side markers, `@world`, `@schedule`, declarations, entity bodies, query bodies, relations, `on` handlers and hooks, `observe`, events and `emit ... to/except`, services, attributes (inline and own line), the comma rule (O-04) and the query lexing rule. Luau statements and types pass through untouched (reuse what Mint's parser/skeleton does for Luau passthrough). Spans on every node. Tests: every example block of `SPEC_DRAFT_v2.md` that the spec says parses; one negative test per diagnostic.

### R1-M3. Semantic analysis
Project index and registry (components, tags, relations, resources, events, schedule phases, startup file stems); default-world resolution; struct name check and annotation check (O-01); the `x op= v` to `set` rewrite decision (O-03) and read-only checks; query term kinds and the binding rule (O-21); phase declaration checks, sides and RunService event rules (Q15c); `@remote`/`emit` audience rules (O-14b); every `MAPLE05xx` diagnostic of SPEC section 13 with source locations. Diagnostic catalog and `maple explain` in the Mint style.

### R1-M4. Code generation
Readable Luau per `CODEGEN_NOTES.md`: registry module, per-file modules, per-side entry points, scheduler wiring, query loops with the rewrites, hooks, observers, events with cursors, lifecycle hooks (D022 scope), `@cached`. **Line correspondence (O-12):** reuse the approach found in Mint (edit model plus line-count invariant, see `CODEGEN_NOTES.md`); user-logic lines keep their numbers; declarations are hoisted without shifting later lines. Decide and document where generated scaffolding goes when a file has fewer leading lines than the scaffolding needs (for example a padded one-line prelude, or scaffolding after the logic with forward declarations) and show it on at least one file with no leading comments. The runtime (`maple/runtime/`, vendored jecs, and the runtime assets) is copied into the build output the way Mint ships its runtime assets. Source map file for `maple map`.

### R1-M5. Golden acceptance on the real compiler
For each of the 21 goldens: `maple build` its `input.mple` files, run a **behavioural test against the real output** (adapt `test.luau`: no injected scaffolding; observe behaviour through something the compiled code really does, such as a result table the test reads from the world or a test-only module the input declares), and run the **line-correspondence check on the real output**. `expected.luau` stays as the readability reference; list every difference between real and hand-written output in `docs/maple/GOLDEN_DIFF.md` with a verdict (acceptable / fix compiler / fix reference). Mutation self-tests for the new checks.

### R1-M6. CLI
`maple build`, `check` (output through luau-lsp with the new type solver flag from Q13, errors mapped back to `.mple` through the source map), `init` (project template with a Rojo project file), `map`, `explain`, `doctor`, `watch` if cheap. Reuse Mint's CLI structure by copying (O-19). Error output in the Mint style with codes and spans.

### R1-M7. Signals (N9, O-20)
`signal` declaration, `:Fire`, `:Connect` using Mint's syntax and runtime copied into Maple (and the vendored SignalPlus it needs). Golden and behavioural test. If Mint's source shows the syntax cannot be used as written in the draft, decide and log.

### R1-M8. Studio example for the owner (O-22)
`examples/` project: a small ECS game (movers, a hostile with health, a hook, an observe, an event, a schedule using at least `Heartbeat` and `PreRender`, `@collection` on a tagged Part, `@linked` on a Part, a startup hook) compiled by `maple build`, with a Rojo project file. `docs/maple/STUDIO_CHECK.md`: exact steps (install, build, `rojo serve`, what to click, what output to expect in the Studio output window, what to report back as `ID: pass/fail/partial` with the real text). Everything that only Studio can show is listed there and marked "not verified here".

### R1-M9. Documentation and closeout
Update `README` of Maple (what it is, how to build), `CODEGEN_NOTES.md`, `OWNER_CHECKS.md`, `BACKLOG.md` (including the Mint lint classification of O-20, the Windows flake, deferred items), `THIRD_PARTY_NOTICES.md` for everything copied from Mint. Generate `ROUND_SUMMARY.md` (rule 4): decisions ranked by importance for the owner, and a reading list (file, section, why, what to look for, effort).

## 5. Priority and what to cut first

Never cut: R1-M0, M1, M2, M3, M4, M5. Next: M6 (`build`, `check`, `init`), M8. Cut first, in this order: M6 `watch` and `doctor`, M7, M9 beyond the required files, the less common golden behaviours (observe with several terms, relations) only if the compiler cannot express them yet (then list them as failing with the reason).

## 6. Deferred (not this round)

Replication and `@remote` runtime (parse and diagnostics only), multi-world, editor tooling (tree-sitter, LSP, Zed, VS Code), the docs site, executing the rename of the Mint tree, the transport choice, moving Maple libraries.

## 7. Owner checks (write into `OWNER_CHECKS.md` with exact commands; anything that writes runs in `cd (mktemp -d)`)

- **R1-01** `bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$status"` and `git status --short`; report exit code, time taken, failures.
- **R1-02** Build the example (`maple build`) and open it in Roblox Studio following `STUDIO_CHECK.md`; report each step as `ID: pass/fail/partial` with the real output text.
- **R1-03** Read three compiled outputs (the example's query loop, hooks, schedule) next to their `.mple` source: is the Luau readable? Are line numbers in a Studio error message the same as in your `.mple` file? (Provoke one error on purpose as the steps say.)
- **R1-04** Read `ROUND_SUMMARY.md`; overrule decisions by id.
- **R1-05** `maple check` on a file with an error you write: does the message point at the right `.mple` line?

## 8. Closeout

Final message: status table per milestone (commit, decision numbers, proof with gate log and EXIT), counts (goldens passing on the real compiler N of 21, diagnostics implemented N of N, parser tests, mutation tests), what is **not verified here** (everything that needs Studio), skipped and cut items with reasons, the real CI state per job of the final head, the owner checks, the quoted `ROUND_SUMMARY.md`, and genuine questions or "none".
