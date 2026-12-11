//! R1-M4: emit every golden input with the real compiler and run the
//! line-correspondence check (O-12) against the emitted modules.
//! Outputs land in `maple/codegen/real-output/` (git-ignored) and are
//! checked by `maple/codegen/line-correspondence-real.lua` under Lune.

mod common;

use maple_core::codegen::{self, EmitOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn emit_all_goldens_and_check_lines() {
    let root = repo_root();
    let out_dir = root.join("maple/codegen/real-output");
    std::fs::create_dir_all(&out_dir).expect("create real-output");

    let mut goldens: Vec<(String, String, PathBuf)> = Vec::new();
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("maple/golden"))
        .expect("golden dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let input = dir.join("input.mple");
        if !input.exists() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let source = std::fs::read_to_string(&input).expect("read input");
        let display = format!("maple/golden/{name}/input.mple");
        let tree = codegen::parse_project(&source, &input)
            .unwrap_or_else(|e| panic!("{name}: parse failed: {:?}", e.0));
        let opts = EmitOptions {
            display_path: display,
            runtime_prefix: "../../runtime".into(),
            ..Default::default()
        };
        let result = codegen::emit_project(&tree, &source, &opts)
            .unwrap_or_else(|e| panic!("{name}: emit failed: {:?}", e.0));
        std::fs::write(out_dir.join(format!("{name}.luau")), &result.output)
            .expect("write output");
        goldens.push((name, source, input));
    }
    assert!(goldens.len() >= 21, "expected 21 goldens, got {}", goldens.len());

    // M1 (O-23): re-emit every golden for the Roblox target — instance
    // requires resolved against `roblox.project.json` (every require pair
    // must resolve: `take_errors` is asserted empty). Pure emission, no
    // Lune; `line-correspondence-real.lua` then checks this output too.
    let roblox_out = root.join("maple/codegen/real-output-roblox");
    std::fs::create_dir_all(roblox_out.join("maple")).expect("create real-output-roblox");
    let roblox_project = root.join("maple/codegen/roblox.project.json");
    for (name, source, input) in &goldens {
        let tree = codegen::parse_project(source, input)
            .unwrap_or_else(|e| panic!("{name}: parse failed: {:?}", e.0));
        let opts = EmitOptions {
            display_path: format!("maple/golden/{name}/input.mple"),
            runtime_prefix: "../../runtime".into(),
            target: maple_core::codegen::BuildTarget::Roblox,
            rojo: Some(
                maple_core::rojo::RojoMap::load(&roblox_project)
                    .unwrap_or_else(|e| panic!("{name}: rojo map: {e}")),
            ),
            out_dir: Some(roblox_out.clone()),
            ..Default::default()
        };
        let result = codegen::emit_project(&tree, source, &opts)
            .unwrap_or_else(|e| panic!("{name}: roblox emit failed: {:?}", e.0));
        let errors = opts.take_errors();
        assert!(
            errors.is_empty(),
            "{name}: roblox requires did not resolve: {errors:?}"
        );
        std::fs::write(roblox_out.join("maple").join(format!("{name}.luau")), &result.output)
            .expect("write roblox output");
    }

    // Line-correspondence + mutation self-test under Lune (O-12).
    // Tool lookup and the skip/fail policy are D046 (tests/common).
    match common::require_lune(&root) {
        common::Lune::Found(lune) => {
            let status = Command::new(&lune)
                .args(["run", "line-correspondence-real.lua"])
                .current_dir(root.join("maple/codegen"))
                .status()
                .expect("run lune");
            assert!(status.success(), "real-output line correspondence failed");
        }
        common::Lune::Skip(msg) => {
            eprintln!("{msg}");
        }
        common::Lune::Missing(msg) => panic!("{msg}"),
    }
}
