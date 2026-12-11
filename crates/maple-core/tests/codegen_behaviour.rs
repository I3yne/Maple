//! M5: behavioural runs of all 21 goldens on the REAL compiler output.
//!
//! For each golden this emits `input.mple` through `emit_project` (plus the
//! registry module for 13-registry), rewrites `test.luau`'s
//! `require("./expected")` to the real output (the only adaptation — no
//! injected scaffolding), writes both into `maple/codegen/real-output/`, and
//! runs the adapted test with lune. The golden `expected.luau` stays the
//! readability reference; deltas go to `docs/maple/GOLDEN_DIFF.md`.

mod common;

use maple_core::codegen::{self, EmitOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn all_goldens_behave_on_real_output() {
    let root = root();
    // D046: this test executes Lune scripts. Without lune it skips with
    // a loud note (plain `cargo test` in CI rust jobs stays green); the
    // Maple gate sets MAPLE_REQUIRE_TOOLS=1, which turns the skip into a
    // failure so the gate can never silently drop its behavioural runs.
    let lune = match common::require_lune(&root) {
        common::Lune::Found(path) => path,
        common::Lune::Skip(msg) => {
            eprintln!("{msg}");
            return;
        }
        common::Lune::Missing(msg) => panic!("{msg}"),
    };
    let golden_dir = root.join("maple/golden");
    let out_dir = root.join("maple/codegen/real-output");
    std::fs::create_dir_all(&out_dir).unwrap();

    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&golden_dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert!(dirs.len() >= 21, "expected at least 21 golden directories, got {}", dirs.len());

    let mut failures: Vec<String> = Vec::new();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let input_path = dir.join("input.mple");
        let source = std::fs::read_to_string(&input_path).unwrap();

        // --- real compiler output -------------------------------------
        let rel = format!("maple/golden/{name}/input.mple");
        let opts = EmitOptions {
            display_path: rel,
            runtime_prefix: "../../runtime".to_string(),
            ..Default::default()
        };
        let tree = codegen::parse_project(&source, &input_path).expect("parse");
        let result = codegen::emit_project(&tree, &source, &opts).expect("emit");
        std::fs::write(out_dir.join(format!("{name}.luau")), &result.output).unwrap();

        // 13-registry's test drives the registry module, not Gen.
        let registry = codegen::emit_registry_module(&tree, &opts);
        std::fs::write(out_dir.join(format!("{name}.registry.luau")), &registry).unwrap();

        // --- adapt the behavioural test --------------------------------
        // SignalPlus reads `script:GetAttribute` at load and `task.spawn`
        // at fire time; outside Roblox neither global exists. Mint's
        // round15_real.rs shims them through getfenv(0) — same pattern,
        // harmless for tests that never load Signal.
        const HOST_SHIMS: &str = "(getfenv(0) :: any).script = { GetAttribute = function() return false end }\nif (getfenv(0) :: any).task == nil then\n\t(getfenv(0) :: any).task = require(\"@lune/task\")\nend\n\n";

        // A committed `test-real.luau` is the authoritative adaptation for
        // goldens whose original test drives expected-only instrumentation
        // (GOLDEN_DIFF); otherwise swap the require in test.luau.
        let committed = dir.join("test-real.luau");
        let test_out = out_dir.join(format!("{name}.test.luau"));
        if committed.is_file() {
            let adapted = std::fs::read_to_string(&committed).unwrap();
            assert!(
                !adapted.contains("./expected"),
                "{name}: committed test-real must target the real output"
            );
            std::fs::write(&test_out, format!("{HOST_SHIMS}{adapted}")).unwrap();
        } else {
            let test_src = std::fs::read_to_string(dir.join("test.luau")).unwrap();
            let adapted = test_src
                .replace(
                    "Registry = require(\"./expected\")",
                    &format!("Registry = require(\"./{name}.registry\")"),
                )
                .replace(
                    "Gen = require(\"./expected\")",
                    &format!("Gen = require(\"./{name}\")"),
                );
            assert!(
                !adapted.contains("./expected"),
                "{name}: every ./expected require was rewritten"
            );
            std::fs::write(&test_out, format!("{HOST_SHIMS}{adapted}")).unwrap();
        }

        // --- run -------------------------------------------------------
        let output = Command::new(&lune)
            .arg("run")
            .arg(&test_out)
            .current_dir(&root)
            .output()
            .expect("lune runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            failures.push(format!(
                "{name}: exit {:?}\n{stdout}{stderr}",
                output.status.code()
            ));
        } else if stdout.contains("FAIL") {
            failures.push(format!("{name}: reported FAIL\n{stdout}{stderr}"));
        } else {
            // Show the passing run's summary line.
            let summary = stdout
                .lines()
                .find(|l| l.contains("PASS"))
                .unwrap_or("(no PASS line)")
                .to_string();
            println!("ok behaviour {name}: {summary}");
        }
    }

    assert!(
        failures.is_empty(),
        "behavioural failures on real output:\n{}",
        failures.join("\n----\n")
    );
}
