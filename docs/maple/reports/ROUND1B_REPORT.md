A. Branch arena/d24c9428-maple (ff to round1-compiler); final head 6b3e0f0 "R1b-M5:
owner-report.sh sources docs/MINT/tools/env.sh" (this report + final gate log =
docs-only commit on top, identical code); PR #2 open; CI of 6b3e0f0, gh run
48852352572, real per job: Maple gate success; Rust (ubuntu-latest) success; Rust
(windows-latest) success; Docs site success; Zed extension success; Catalog and
extension success.

B. Gate at the final head: EXIT=0, wall 14.2 s, 128 tests / 0 failing (failing
names: none), working tree clean after the gate: yes. Full log:
docs/maple/reports/ROUND1B_gate_final_6b3e0f0.log (typecheck leg: 15 allowlisted
findings, no new findings; line-correspondence 44 PASS).

C. R1b-M0 — done — CI 6/6 at c5c67db (gh run 48791788988), ff push both branches.
R1b-M1 — done — cargo test -p maple-cli --test roblox_target (4 passed).
R1b-M2 — done — grep -n runStartup examples/first-game/runner.client.luau (line 13).
R1b-M3 — done — bash scripts/selftest-typecheck.sh (15 keys, mutation-proven).
R1b-M4 — done — bash scripts/gen-round-summary.sh --check (53 decisions, fresh).
R1b-M5 — done — this report; owner-report.sh ready (E1).

D. Not verified here: Roblox Studio steps S1–S6 (R1-02/STUDIO_CHECK); owner-machine
tool versions (R1-01/check-versions); readable-output review and maple check
message (R1-03/R1-05); PR review + license check (R0-02).

E. Needs from owner:
E1. Run `bash scripts/owner-report.sh` and upload /tmp/owner_report.txt.
E2. Decision (yes/no, recommend yes): keep D052's 15-key typecheck allowlist as
the gate baseline (11 are lints mirroring source or uniform prelude locals).
E3. Studio: run docs/maple/STUDIO_CHECK.md S1–S6 on the pre-built example;
expected S5 line "hostile entered:100"; report "S#: pass/fail".

F. High-importance decisions (generated ROUND_SUMMARY):
D052 — typecheck gate allowlist — confirm the baseline (E2).
D050 — boot passes side/collectionService/registry to Gen.build — harness-pinned.
D049 — build-time rewrite of copied runtime/vendor requires — sources stay Lune.
D042 — build output layout + per-side boots — the out/ tree shape.
D048 — maple build defaults to Roblox; --target lune byte-identical.
D044 — signals ship Mint runtime + vendored SignalPlus (N9/O-20).
D040 — emitter line model / spill rules (O-12 foundation).
D035 — query loop binding rule (run-verified vs vendored jecs).
D011 — optional query terms use get, not a jecs modifier.
D025 — sides of @world/@schedule files. D024 — signal keyword in Round 1.
D021 — on change drops old. D020 — in <World> meaning. D018 — SPEC re-based.
D012 — side is a file attribute. D008 — struct/entity name matching.

G. For the supervisor:
docs/maple/ROUND1B_PLAN.md — the M0–M5 contract this report closes.
docs/maple/TYPECHECK.md — every finding class + the eleven M3 fixes.
docs/maple/ROUND_SUMMARY.md — generated decision list (F-03 authority).
scripts/owner-report.sh — E1's one-command evidence collector.
docs/maple/reports/ROUND1B_gate_final_6b3e0f0.log — gate proof.

H. Own: needs — owner runs E1/E3; risks — sandbox cargo 1.97/lune 0.10.5 vs owner
1.100/0.11.1 (gate checks versions, unverified on owner box); the selftest's
Roblox-golden asset sync mirrors build.rs and must follow any layout change; 11
LocalUnused deferred to BACKLOG. More time: Studio pass, fixing baselined lints.

Next round: ask for /tmp/owner_report.txt plus the S1–S6 outputs to close
R1-01/02 without guessing.
