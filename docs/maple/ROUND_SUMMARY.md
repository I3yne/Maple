# ROUND_SUMMARY.md — Round 0b (fix-up of Round 0, branch `round0-foundation`, PR #1)

Every decision of this round, one line each: **id — what — why — main
alternative — importance — full entry** (`docs/maple/DECISIONS.md`). High
importance first. **[syntax]** marks decisions that change or fix syntax the
owner must accept. Round 0 decisions that this round *changed* are marked
**(changed)**; unchanged Round 0 decisions (D001–D014, D016) live in DECISIONS
§Round 0.

## Decision summary

| id | what | why | main alternative | importance |
|---|---|---|---|---|
| **D018** **[syntax]** | `SPEC.md` re-based on `SPEC_DRAFT_v2.md`; diagnostics renamed to `MAPLE0501`–`MAPLE0515` | the draft is the accepted syntax source (plan acceptance); v1's `MINT_MAPLE_*` never shipped | keep the Round 0 v1-based spec (rejects the draft) | **high** — DECISIONS D018 |
| **D019** **[syntax]** | `@schedule`/`@world` are attribute-only files; `phase on @world` dropped | draft §3/§12: those files contain only their own statements; draft never uses `phase on @world` | keep `phase on @world` as sugar (invented, not in draft) | **high** — DECISIONS D019 |
| **D021** **[syntax]** | `@remote` events cannot appear under `@schedule`/`@world`/`@phase`/`@hook`; emit validation narrowed | draft §3: file kinds decide; O-14b: no audiences on plain events; `@phase` handlers must be functions | allow `@remote` event decls in event files (round-1 engine needs them) | **high** — DECISIONS D021 |
| **D028** **[syntax]** | Type system per draft: `type` = struct only, `let` inference only, `: T` on params/fields/returns, `?` optional params, `array[T]` | draft §4/§6 use these and never the v1 forms | v1 forms (`{x: number}`, `let x: number =`) | **high** — DECISIONS D028 |
| **D017 (0b)** **[syntax]** | All 21 golden `expected.luau` re-written to draft syntax (and 12 inputs too) | plan acceptance: "rewrite every input.mple and golden to the draft syntax" | leave goldens on v1 syntax (directly contradicts the plan) | **high** — DECISIONS D017 + GOLDEN_COVERAGE |
| **D032 (changed D015)** | Mint-git cause removed: `zed_check` patched (rev cache + upstream fetch origin), `scripts/prepare-mint-git.sh` **deleted**, CI steps removed | plan B6 "prefer removing the cause"; the script needed a manual step, GNU grep, network, and a nested `.git` proof | keep + make the script idempotent/portable (nested repo stays) | **high** — DECISIONS D032 (D015 marked superseded) |
| **D019a** — part of D018 | diagnostics numbering `MAPLE05xx` adopted | keeps the D008/D014 table with renamed codes | keep `MINT_MAPLE_*` names | medium — DECISIONS D018 |
| **D020** **[syntax]** | `spawn()` takes no args; entity gets the world via the optional world parameter (O-11) | draft §8.1; `Main` is not in the draft | invent a `Main` global (invented) | medium — DECISIONS D020 |
| **D022** | Runtime events = the seven jecs hooks + two observers + EventStore (`Added`, `Changed`, `Removed`, `Despawn`, `AddedPairs`, `RemovedPairs`, `ChangedPairs`, `onAdded`, `Changed`) | run evidence: jecs hooks exist; `onAdded`/`Removed`/`ChangedPairs` do not (not documented, no examples) | expose all nine Mint names (two would need engine support) | medium — DECISIONS D022 |
| **D023** **[syntax]** | `@phase` names must exist in both event files; `world:changed` multi-listener is fine but raw `OnChange` registration must match Mint's order-sensitive rule (`C25`) | run evidence Q15; `world:changed` fires for multiple listeners | silence the C25 warning (hides a Mint-behaviour difference) | medium — DECISIONS D023 |
| **D024** **[syntax, deferred]** | SignalPlus/Signal events cut from scope; `signal` is a Round 1 needs-owner syntax decision (N9) | no usable Lune harness for signals; draft §4 does not fix their shape | pick a signal syntax now without a runnable example | medium — DECISIONS D024 |
| **D029** | Golden conventions: multi-file `input.mple` headers (`-- ==== FILE:`) + packed preludes for O-12 | one input file per directory (plan) while handlers need `@world`; line check needs every emission on source line | one input file per directory, weaken the check | medium — DECISIONS D029 |
| **D030** | Observer `excluded` option; re-match from an excluded term's removal **ignores that term** (`world:has` is stale inside `removed`, Q17) | draft `!Dead`; probe output recorded | `task.defer` re-match (extra scheduling) | medium — DECISIONS D030 |
| **D031** **[syntax]** | Lifecycle hooks → module-local listener tables (construct after body, destroy before delete); `e.despawn()` → `world:delete(e)`; two `observe`s → two observers | jecs has no lifecycle signal; `world:despawn` does not exist (run); merging hides source structure | `runtime/lifecycle.luau` now (deferred to Round 1, BACKLOG) | medium — DECISIONS D031 |
| **D033 (changed D017)** | Windows flake: quiescence wait added to `watch_brings_the_file_back_on_the_next_rebuild`; **proof pending Windows CI** | recorded flake = in-flight first rebuild racing the 600 ms window | leave the flake (accepted red: none — not allowed) | medium — DECISIONS D033; BACKLOG keeps it until Windows is green |
| **D025** | Q15 sides come from the file a handler is written in (`Main.luau`/`client.luau`) | both sides can register the same event; the table is evidence, not invented | per-VM side tables (design detail, not fixed by inputs) | low — DECISIONS D025 |
| **D026** | Q15 usable events = the 8 that produced runs; `RobloxGuiFocusedChanged`/`Misprediction`/`Rollback` excluded | run output in ROUND0_SPIKE; official docs agree on security | count all 9 (two never observed) | low — DECISIONS D026 |
| **D027** | Files under `docs/MINT/` are editable under I-11 with a log; no Mint file changed before B6 | I-11 says edit freely when it helps; plan requires logging | treat docs/MINT as read-only (I-11 explicitly says it is not) | low — DECISIONS D027 |

**Mint files touched this round (I-11 log):** `docs/MINT/scripts/zed_check.py`
(D032, cause removal), `docs/MINT/crates/mint-cli/tests/strict_luaurc.rs`
(D033, D017 flake). Nothing else under `docs/MINT/`.

## Reading list (ordered — first what most affects Round 1)

1. **`SPEC.md` §16–§17** (grammar + worked example) — *why:* Round 1's
   parser/codegen implement exactly this. *Look:* `phase on` in both files,
   `emit` audiences, the type-system lines. *Effort:* medium (~180 lines).
2. **`SPEC_REBASE.md`** (all 18 rows) — *why:* every place I resolved a
   mismatch between the Round 0 spec and your draft. *Look:* the "Needs owner
   decision" rows (N7–N9) and any row whose resolution you'd phrase
   differently. *Effort:* short.
3. **`SPEC.md` §14 open list** (N7 transport, N8 Mint lints, N9 signal
   syntax) — *why:* these are the only syntax/vocab gaps the round left open.
   *Effort:* short.
4. **`GOLDEN_COVERAGE.md`** — *why:* the twelve features × 21 goldens map;
   tells you which evidence file proves what. *Look:* rows 10–12 (new this
   round) and the B3b rewrites. *Effort:* short.
5. **`CODEGEN_NOTES.md`** — *why:* the packing rule (why preludes are
   compressed), the O-12 line-correspondence contract, and the
   observe/two-observer emission sections that round 1 must follow. *Effort:*
   medium.
6. **`ROUND_SUMMARY.md` §decision summary** (this file) — *why:* one line
   per decision before reading any full entry. *Effort:* short.
7. **`DECISIONS.md` entries D018–D024, D028, D032** — *why:* the full
   what/why/alternatives for every high-importance decision. *Effort:*
   medium.
8. **Three goldens: `maple/golden/16-query-ops`, `18-hooks`,
   `20-q15-schedule`** — *why:* query loop, hooks, and schedule emission in
   packed form — the shapes round 1 generates. *Effort:* medium.
9. **`REPLICATION_DESIGN.md` §1, §4** — *why:* the O-15 surface (`@replicated`
   levels, runtime visibility, default nobody) that round 1 implements.
   *Effort:* short.
10. **`OWNER_CHECKS.md` R0-01…R0-07, R0b-01…R0b-05** — *why:* the
    verifications only you can run (gate, PR review, syntax acceptance).
    *Effort:* short.

**What I would read before starting Round 1:** items 1, 2, 4, 5 and the
entries for D018–D024 — that set fixes the grammar, the evidence map, and the
codegen conventions; everything else is reference.

## Overrule pointers

Anything in the table above can be reversed by telling the supervising chat
the decision id (full procedure in each DECISIONS entry): the high-importance
ones first — **D018, D019, D021, D028, D017(0b), D032** — then the medium
ones you care about (**D020, D022, D023, D024, D030, D031, D033**).
