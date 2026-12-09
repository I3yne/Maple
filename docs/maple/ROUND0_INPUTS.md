# Round 0 inputs (facts and owner decisions; facts only)

Written by the supervising chat from the owner's messages. The agent records new owner observations here verbatim and never edits the owner's decisions. Labels: **OWNER** = the owner decided it. **PROPOSED** = recommended by the supervising chat, the owner has not yet confirmed it; the agent may build on it provisionally and must log it in `DECISIONS.md` as "provisional". **UNVERIFIED** = a claim nobody has checked with a run or the source.

## 1. Project facts

- I-01 **OWNER.** The new project is called **Maple**. It is derived from **Mint** (`https://github.com/I3yne/Mint`, a Luau superset compiler written in Rust, all code written by AI agents). Mint stays as it is. Mint is waiting for real game testing; Maple is the work done meanwhile.
- I-02 **OWNER.** Maple changes the model from OOP (Mint: classes, Systems, components as objects) to **ECS**. The syntax, the way of writing code and the compilation model change a lot. The tool-chain around the compiler should be reused as much as sensible.
- I-03 **OWNER.** The runtime ECS is **jecs** (not rewritten). Maple may add tools and features that jecs lacks or that an ECS user normally has to write by hand.
- I-04 **OWNER.** Source file extension is **`.mple`**. `.maple` (too long) and `.mp` are rejected.
- I-05 **OWNER.** Output is readable Luau (as Mint). Maple stays a source-to-source compiler.
- I-06 **OWNER.** Vendoring: `vendor/jecs/` comes from a Wally install of jecs, placed by the owner, unmodified. `vendor/trove` and `vendor/signalplus` come from the Mint snapshot (unmodified Trove 1.8.0 and SignalPlus 3.7.2 according to Mint's README) and are kept only if Maple uses them.
- I-07 **OWNER.** Method for this and later rounds: finish a whole round, then the owner tests once. Anything that cannot be done is skipped with a logged reason and the agent continues with what can be done. The agent may be interrupted by a tool-call limit and the owner then types "continue", so progress must be saved in `docs/maple/PROGRESS.md` and pushed regularly (see plan section 5).
- I-08 The owner does not need to save usage quota; large complete rounds are preferred.
- I-10 **OWNER (statement, layout not verified).** The repository `Maple` already exists on GitHub with remote and push set up. It contains the Mint import, `vendor/` (jecs and the Mint vendors) and **Mint's documents under `docs/MINT/`**. Only the plan files were still to be added. Where `AGENT_WORKFLOW.md` and `SPEC_DRAFT_v1.md` are placed is stated in the plan (`docs/maple/`); if a file is not where the plan says, search the repo, record the real path in `PROGRESS.md`, and do not guess.

## 2. The draft spec

- I-09 `docs/maple/SPEC_DRAFT_v1.md` is a draft produced by the owner in a chat with another AI (not Claude, not the coding agent). **UNVERIFIED** as a whole: every statement in it about jecs, Luau, Roblox or Wally is a claim until the spike checks it. Owner decisions in this file win over the draft. The draft file itself is never edited; the working spec is a new file (`docs/maple/SPEC.md`).

## 3. Owner decisions on the supervising chat's gap list

The supervising chat listed gaps in the draft; the owner answered. Numbers are the supervising chat's gap numbers.

- O-01 (gap 1) **OWNER.** `struct` is **not** written in the `entity` syntax (no `entity slime: Slime`). The compiler only compares **by name**: an `entity slime { ... }` is checked against the struct whose name matches. *Supervising chat's reading, to be confirmed in the spec:* the match ignores the case of the first letter (`slime` ↔ `Slime`); an anonymous/dynamic `entity { ... }` has no struct check; whether `local e: Slime = entity {...}` gives an explicit check is left to the agent (log it).
- O-02 (gap 2) **OWNER.** If no world is named, the **default world is always the fallback**, including when the world of `e` cannot be known from scope (for example `e` is a function parameter). The draft forgot to say this.
- O-03 (gap 3) **OWNER.** When code changes a loop variable that holds a **non-table component value** (for example `hp -= 1` where `hp` came from `Health: number`), the compiler **rewrites it to a `set`** on the right world. The explicit `e.set(Component, value)` form is supported as well. (For table-valued components the draft mutates fields in place, `pos.x += ...`; whether `on change` hooks fire for that is an open spike question, see plan M0 Q5.)
- O-04 (gap 4) **OWNER.** Comma rule for **Maple's own brace syntax only** (entity bodies, query bodies, component/struct/event bodies and similar): if the `{ ... }` is on **one line**, items must be separated by `,`; if it spans **several lines**, commas are optional everywhere. Luau's own tables and syntax keep Luau's rules. *Implication for the grammar (agent to confirm):* in a query body a term can start at a line start with a prefix operator (`-`, `!`, `&`, `?`, `+`), so `Position` newline `-Velocity` is two terms and there are no binary operators inside a query body.
- O-05 (gap 5) **OWNER.** **Phases have no built-in names.** `Input`, `Update` and the other phase names in the draft are only examples: every phase is named by the user and **must be declared in the `@schedule` file**. `on <Phase>` with a phase that is not declared there is a compile error. The only names Maple itself provides are the startup hooks the draft lists (`PreStartup`, `Startup`, `PostStartup`, `Ready`); the agent checks the spec so that nothing else is implied built-in, and the spec text must say plainly that declaring phases is mandatory. **Order inside one phase is not a feature:** the language does not promise any order between handlers of the same phase, in the same file or in different files. A user who needs an order declares another phase and uses the phase order of the `@schedule` file. The implementation should still behave the same on every run (agent decides how, logs it) so bugs are reproducible, and the docs must say not to rely on it. There is no read/write conflict check in scope (the supervising chat wrongly said the draft promised one; it did not). If wanted later it goes to `BACKLOG.md`.
- O-06 (gap 6) **OWNER.** Resources are created with **`Main.resource(GameClock, { ... })`**, not `Main.add(...)`. Reading is `Main.get(GameClock)` as in the draft unless the spec changes it (agent decides, logs).
- O-07 (gap 7) **OWNER.** For `@collection tag X`: when an Instance gets the CollectionService tag, **look up whether an entity already exists for that Instance; create one only if not**. The Instance is stored in a **built-in Maple component**. The name is open: candidates `Ref`, `InstanceRef` or another name. The agent proposes one after checking it does not collide with Roblox globals or with the rule that a component name is also a type name (for example `Instance` would collide), and logs it. The supervising chat's recommendation: `InstanceRef` (`Ref` is generic and likely to collide with user code).
- O-08 (gap 8) **OWNER.** Accepted the supervising chat's recommendation: every event type lives in a **double buffer** that rotates at the end of the **home schedule** (the first `schedule` in the `@schedule` file, unless the spec adds an override), and every `for ev in events X` site keeps its own **cursor**, so each reader sees each event exactly once even if its schedule ticks at another rate. Downside noted: one cursor variable per reader site in the generated code; an event lives up to two home ticks. The owner adds: **`schedule` must cover every RunService event**, not only the Heartbeat and RenderStepped of the draft's examples (plan M0 Q15 builds the list from official sources).
- O-09 (gap 9) **OWNER.** There are no Maple-style libraries. Only **plain Luau packages** (Wally, vendored) are supported. Maple libraries that ship `.mple` components, tags or events are not a feature and not planned, so the one-registry-per-project rule needs no package story.
- O-10 (gap 10) **OWNER.** Follow the supervising chat's recommendation: a client-sent `EntityId` in a `@remote(client -> server)` event is **never trusted**. Generated receive code validates it (it exists; later: the sender is allowed to see it) before user code runs. The agent adapts the security checklist in Mint's `REPLICATION.md` (read it; the owner says Mint's docs are under `docs/MINT/`) into the Maple replication design document. Design only in this round.
- O-11 (gap 11) **OWNER.** Extension `.mple` (see I-04).

## 4. Proposals waiting for the owner's confirmation

None. The three proposals of the first version (P-01 phase order, P-02 events, P-03 packages) were decided by the owner: see O-05, O-08 and O-09.

## 5. Things the draft leaves open (carried over from its section 9, still open)

- Transport backend for `@remote` and `@replicated` (Roblox native vs Blink vs ByteNetMax vs custom buffer). Not decided; the design must stay transport-agnostic.
- Moving or adding an entity to another world at run time.
- Which Mint lints to keep, adapt or drop.
- **Multi-world** (`in World`, cross-world id mapping): the supervising chat recommended **deferring the implementation** because id mapping conflicts with "zero overhead" and "readable output". The owner did not object; treat as deferred but keep the syntax free for it (`in <World>` optional everywhere). Design only on paper in the spec.

## 6. Facts about Mint read by the supervising chat (from its README, not verified by a run)

- 656 commits at the time of reading; MIT license; Rust workspace with `crates/mint-cli` and `crates/mint-core`; `runtime/`, `plugins/`, `vendor/`, `tree-sitter-mint/`, `zed/`, `extension/` (VS Code, legacy), `site/` (docs site, English and Thai), `bench/`, `spikes/`, `tests/`, `examples/`.
- Mint's README says some features were verified in Roblox Studio and many only in Lune (headless). Its own docs (`STUDIO_TODO.md`, the site's verification page; in this repo under `docs/MINT/` according to the owner) are the source for per-feature status.
- Mint's pinned tools according to its README: Rust 1.99.1, luau-lsp 1.70.1, Lune 0.11.1, Rojo 7.7.1 (sandbox fallbacks exist). Whether the agent's sandbox has them is an M0 question.

## 7. Facts about jecs found by a web search (the agent must re-check all of them; not verified by a run)

- Repository `https://github.com/ukendio/jecs`; documentation `https://ukendio.github.io/jecs/`. Wally package name shown in the docs: `ukendio/jecs`.
- The docs say components IDs can conflict between worlds and the same IDs must be registered in the same order in each world.
- **The sources disagree about the license** (one page shows MIT, another shows Apache 2.0). The truth is the `LICENSE` file in the vendored copy; `THIRD_PARTY_NOTICES.md` must follow that file.
