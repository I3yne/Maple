# Third-party notices (Maple)

Maple itself is MIT-licensed — see [LICENSE](LICENSE) (© 2026 Label). This file
lists what this repository contains or builds against that Maple did not write.
Each work keeps its own license; the copies vendored here are **unmodified**
unless a row says otherwise. `docs/MINT/` (the imported Mint tree) carries its
own complete notices at
[`docs/MINT/THIRD_PARTY_NOTICES.md`](docs/MINT/THIRD_PARTY_NOTICES.md) — that
file is the authority for everything inside `docs/MINT/`, and is reproduced in
summary below only for the pieces Maple ships as its own runtime.

## Vendored source

| Work | Version | Location | License |
|---|---|---|---|
| [jecs](https://github.com/ukendio/jecs) (Wally package `ukendio/jecs`) | 1.0.15 | `vendor/jecs/` | **MIT** — © 2024 jecs authors. The vendored [`vendor/jecs/LICENSE`](vendor/jecs/LICENSE) file is the authority: public sources disagree (one page shows MIT, another Apache 2.0); per `ROUND0_INPUTS.md` §7 this repo follows the LICENSE file in the vendored copy. |
| [SignalPlus](https://github.com/alindholt/SignalPlus) (kept from Mint) | 3.7.2 | `vendor/signalplus/`, also `docs/MINT/vendor/signalplus/` | MIT — © 2025 Alexander Lindholt ([`vendor/signalplus/LICENSE`](vendor/signalplus/LICENSE)). **Used since Round 1 (D044):** `maple/runtime/Signal.luau` requires it and `maple build` bundles it into `<out>/vendor/signalplus/`. Bytes are unmodified upstream. |
| Mint `runtime/Signal.luau` (copied) | same commit as the Mint tree | `maple/runtime/Signal.luau` (source: `docs/MINT/runtime/Signal.luau`) | MIT — © Mint authors (see [`docs/MINT/LICENSE`](docs/MINT/LICENSE)). Copied under O-19 with one change: the require points at `../../vendor/signalplus/source` instead of `script.Parent.vendor.SignalPlus`. |
| Mint (imported tree) | commit `8c1e258f` (`docs/MINT` import) | `docs/MINT/` | MIT — see [`docs/MINT/LICENSE`](docs/MINT/LICENSE). Maple keeps Mint's runtime modules (Scheduler, events, Signal) as reference and as the source of the `signal` keyword implementation (D024). |

Mint's own notices additionally cover **Trove** (MIT, © 2025 Stephen Leitnick,
`docs/MINT/vendor/trove/`), the **tree-sitter-mint** grammar (derived from
tree-sitter-luau and tree-sitter-lua, MIT, notices kept in
`docs/MINT/tree-sitter-mint/LICENSE`), and the **luau-lsp** test fixtures
(MIT, © Johnny Morganz). See
[`docs/MINT/THIRD_PARTY_NOTICES.md`](docs/MINT/THIRD_PARTY_NOTICES.md) for
versions and rationale.

## Build- and test-time tools (downloaded, not vendored)

Installed by `docs/MINT/scripts/setup-tools.sh` into the git-ignored
`docs/MINT/tools/` (and `/tmp` toolchains); none of their code is committed
here. Versions and licenses are listed in
[`docs/MINT/THIRD_PARTY_NOTICES.md`](docs/MINT/THIRD_PARTY_NOTICES.md)
(Rust/cargo MIT OR Apache-2.0, luau-lsp MIT, Lune MPL-2.0, Rojo MPL-2.0,
tree-sitter MIT).

## Rust dependencies

Mint's crates (`docs/MINT/Cargo.toml`) pull normal crates.io dependencies; the
licenses are those of the crates themselves and are recorded in
`docs/MINT/Cargo.lock` and Mint's own notices file. In this sandbox the gate
builds from the vendored git-source tree (`docs/MINT/.cargo/`, decision D003).
