# Maple

Maple compiles `.mple` files to readable Luau for Roblox: an ECS
front end (worlds, components, queries, schedules, hooks, observers,
events, signals, `@collection`/`@linked` instance bindings) with a
line-preserving emitter — every output line corresponds to one input
line, so a Studio error's line number matches your `.mple` file.

- **Contract:** [`docs/maple/SPEC.md`](docs/maple/SPEC.md) (the
  language) and [`docs/maple/DECISIONS.md`](docs/maple/DECISIONS.md)
  (every decision, with alternatives and an overrule path).
- **Round status:**
  [`docs/maple/ROUND_SUMMARY.md`](docs/maple/ROUND_SUMMARY.md)
  (generated — ranked decisions + reading list) and
  [`docs/maple/PROGRESS.md`](docs/maple/PROGRESS.md).
- **Reference:** the imported Mint tree lives in `docs/MINT/`
  (read-only, O-19); Maple copies from it and changes the copy.

## Build and test

```sh
bash scripts/check-all.sh > /tmp/gate.log 2>&1; echo "EXIT=$?"
```

That is the whole gate: goldens, runtime tests, codegen line
correspondence (real output), behavioural runs of all 22 goldens,
cargo (`--lib --bins --tests`), round-summary freshness, and the
self-tests. It needs `docs/MINT/tools/` (lune, luau-lsp) — see
`docs/MINT/scripts/setup-tools.sh` — and a Rust toolchain; on a cold
sandbox the gate creates the offline `.cargo/config.toml` itself.

Per-milestone commands:

```sh
cargo test -p maple-core           # parser, analyzer, codegen, goldens
cargo test -p maple-cli            # CLI commands
```

## CLI

```sh
maple init [dir]                      # scaffold main.mple
maple check main.mple                 # MAPLE05xx + generated-code check (Q13)
maple build main.mple -o out          # out/maple/{gen,registry,boot-*}.luau
                                      # + runtime + vendor + source map
maple map out/maple/gen.luau.map.json 12   # generated line -> source line
maple explain MAPLE0501               # what a diagnostic means
```

`maple build` writes the layout of decision D042; the source map
(`gen.luau.map.json`, D040) is what `maple map` and the `check`
mapping use.

## Example

[`examples/first-game/`](examples/first-game/) is a small ECS game
(movers, hostile + health, hooks, observes, an event, Heartbeat +
PreRender, `@collection`, `@linked`, a startup hook). Build it with
`maple build examples/first-game/main.mple -o examples/first-game/out`,
then follow [`docs/maple/STUDIO_CHECK.md`](docs/maple/STUDIO_CHECK.md)
to run it in Roblox Studio (owner steps S1–S7; Studio-only behaviour
is marked *not verified here*).

## Layout

| path | what |
|---|---|
| `crates/maple-core` | lexer/parser/analyzer/codegen/sourcemap + runtime assets |
| `crates/maple-cli` | the `maple` binary |
| `maple/golden/` | 22 golden projects: `input.mple` + `expected.luau` (readability ref) + behavioural test |
| `maple/runtime/` | scheduler, events, binding, observer, Signal (copied from Mint, D044) |
| `vendor/` | jecs + SignalPlus (vendored, byte-stable — see `THIRD_PARTY_NOTICES.md`) |
| `docs/maple/` | SPEC, DECISIONS, ROUND_SUMMARY, plans, GOLDEN_DIFF, STUDIO_CHECK |
| `docs/MINT/` | imported Mint reference tree — **never edit** (O-19) |

License: MIT — see [LICENSE](LICENSE).
