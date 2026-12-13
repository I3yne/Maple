# Round 2 plan: finish the compiler and add the LSP (done in one go by Claude Code)

Branch: **`claude-main`**, created from the head of `round1-compiler` (O-26). Open a **draft PR to `main`** after the first push so CI runs. Never merge, never touch `main`. Rules: `CLAUDE.md`, `docs/maple/ROUND0_PLAN.md` section 4, `ROUND1_PLAN.md` section 3, `REPORT_FORMAT.md`. Scope and blanks: O-25 (replication runtime and Studio test are left blank, multi-world deferred), O-27, O-28.

"Usable" means: a Roblox developer can install Maple, write a project of `.mple` files with Wally Luau packages, build it for Roblox with the CLI, get clear errors on the right `.mple` lines, and edit with highlighting and language-server help in Zed.

## Read first
`CLAUDE.md`, `AGENT_WORKFLOW.md`, `ROUND0_INPUTS.md` (all sections, O-25 to O-28 are new), `SPEC.md`, `DECISIONS.md`, `ROUND_SUMMARY.md`, `PROGRESS.md`, `BACKLOG.md`, `MINT_AUDIT.md` (what Mint has for CLI, LSP, tree-sitter, Zed), `CODEGEN_NOTES.md`, `TYPECHECK.md`, `STUDIO_CHECK.md`, `reports/` (latest), `README.md`.

## Milestones

### R2-M0. Start
Record the environment in `PROGRESS.md` (OS, RAM, tool versions, whether network and GitHub work) and adapt (limit parallel jobs if memory is low). Run the gate once as it stands and record the result and time. Open the draft PR. Check CI per job on the real head after every milestone from now on.

### R2-M1. Completeness audit and closing gaps
Write `docs/maple/COMPLETENESS.md`: one row per construct of SPEC and per diagnostic `MAPLE####`, with columns parse / analyze / codegen / behavioural test / line-correspondence test, and the verdict (done / gap / not supported by design). Then close every gap except replication runtime, `@remote` runtime and multi-world, which must give the clear diagnostic of O-28 (list them with their codes in the audit). Add tests for each fix. Known candidates: constructs documented but untested; `watch`-style rebuild behaviour; `.maple.toml` keys; behaviour of `enable`/`disable`, fixed timestep, `observe` with several terms, relation cleanup defaults, `@linked`.

### R2-M2. CLI complete
From `MINT_AUDIT.md` and the draft section 9 decide which Mint CLI commands Maple needs and implement them by copying and adapting (O-19): `watch`, `doctor`, `lints`, `packages sync` (plain Luau Wally packages only, O-09: verify how Mint does it, including its lock/cache file), `setup` if Mint has one. Consistent `--help`, exit codes, messages in the Mint style, `--target roblox|lune` documented. Tests for each command in the gate (use temp dirs, never write into the repo).

### R2-M3. Lints and typecheck baseline
Fix the generated-code lints that are cheap to fix and shrink the typecheck allowlist (O-27); explain each key that remains. Classify every Mint lint (generic / OOP-specific / unknown) in `BACKLOG.md` (N8 second half) and port the generic ones that make sense for Maple with tests; the rest stay listed.

### R2-M4. Parser error recovery (needed by the LSP)
The language server must work on files that are being typed. Check whether the parser/analyzer produce a usable partial tree and still report several errors (study how Mint's LSP handled this). Add recovery where missing: at least statement- and declaration-level resynchronisation, with tests built from mutated golden inputs (delete a token, truncate a file, duplicate a brace); the parser must never panic or loop on any input (add a bounded fuzz-style test in the gate).

### R2-M5. Language server
A `maple lsp` subcommand (or a separate binary; copy the structure of Mint's server per O-19 and decide, logged) speaking LSP over stdio. Required: diagnostics for the whole project on open/change/save (all `MAPLE####` with ranges, cross-file semantics: registry, phases, structs), hover (declaration kind, type/fields, phase and event info, diagnostic code explanation), go to definition (components, tags, relations, resources, structs, events, phases, startup file stems), find references, document and workspace symbols, completion (declaration names in query/entity bodies, phase names after `on`, RunService event names in `schedule`, keywords and attributes by context, struct names). Forward Luau diagnostics from `luau-lsp` mapped through the source map when the tool is present (as `maple check` does); degrade cleanly when it is not. Nice to have, cut first: rename, code actions (for example "declare phase in @schedule"), signature help, formatting. Verify the protocol facts you rely on (message shapes, capabilities, position encoding) in the official LSP specification, not from memory. Tests in the gate: scripted JSON-RPC sessions over stdio against fixture projects (initialize, open, change, diagnostics, hover, definition, completion, references, symbols, shutdown), plus mutation self-tests.

### R2-M6. Editor integration
Tree-sitter grammar for Maple (copy Mint's and adapt to SPEC section 16, with highlight/indent/outline queries and a corpus of tests; every golden input and every SPEC example must parse without error nodes). Zed extension (copy Mint's, set to launch `maple lsp`, language config for `.mple`, comment syntax, brackets). The existing Zed/grammar checks of Mint are copied and adapted, not edited in place. A VS Code extension is out of scope. Document install steps in `docs/maple/EDITORS.md` and add the editor checks to `OWNER_CHECKS.md` (the sandbox cannot open Zed: mark "not verified here").

### R2-M7. Documentation
User-facing docs in markdown (no site): `README.md` (what Maple is, install, five-minute start), `docs/GETTING_STARTED.md`, `docs/LANGUAGE.md` (reference for every construct with examples, generated or checked against SPEC so they cannot drift; examples compile in a test), `docs/CLI.md`, `docs/DIAGNOSTICS.md` (every code with cause and fix, checked against `maple explain`), `docs/EDITORS.md`, `docs/ARCHITECTURE.md` (pipeline for contributors, how to add a construct). Update `THIRD_PARTY_NOTICES.md` for everything newly copied.

### R2-M8. Release hygiene
Version number, `CHANGELOG.md`, install instructions (`cargo install --path ...`), the CI matrix covers the LSP tests and Windows, `maple --version` prints version and build info, `scripts/owner-report.sh` collects everything the owner must run (gate, versions, example build, LSP smoke test, git status) into one file.

### R2-M9. Closeout
Update `OWNER_CHECKS.md`. **Leave the Studio steps and the replication runtime blank as pending** (O-25): only restate them in the report as "not verified / not done by design". Final report as `REPORT_FORMAT.md` says, including the real CI state per job of the final head, the gate time, and in section H what you would want to know before the next round.

## Priority and cuts
Never cut: M0, M1, M2 (`watch`, `packages sync` first), M4, M5 (diagnostics, hover, definition, completion, symbols). Then M3, M6, M7, M8. Cut first, in order: LSP rename and code actions, `doctor`, the Mint-lint ports, VS Code (already out), M7 beyond README/GETTING_STARTED/LANGUAGE/CLI.

## Deferred
Replication and `@remote` runtime, multi-world, the Roblox Studio test, docs website, VS Code extension, Maple libraries.
