//! M1 (O-23): the Roblox target end to end.
//!
//! * `roblox_target_boots_in_fake_datamodel` builds the example with the
//!   default (roblox) target into a hermetic out dir, asserts the output
//!   has **no file-path requires** (c), then boots it under Lune through
//!   a fake DataModel built from a Rojo project (a) — the harness runs
//!   startup and one scheduler tick with fake services.
//! * `example_rojo_project_builds_with_rojo` runs `rojo build` on the
//!   committed example project (b), after a default-discovery build
//!   populates `examples/first-game/out`.
//!
//! Tool lookup follows D046: env var, then PATH, then the known local
//! install; a missing tool skips with a loud note naming
//! `MAPLE_REQUIRE_TOOLS=1` (which the gate sets), so plain `cargo test`
//! in CI jobs without Lune/Rojo stays green.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "maple-roblox-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// D046 lookup order: env var, then PATH, then the known local install
/// (relative to the repo root).
fn lookup_tool(env_key: &str, command: &str, local_rel: &str, root: &Path) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(env_key) {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in [command.to_string(), format!("{command}.exe")] {
                let candidate = dir.join(&name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let local = root.join(local_rel);
    local.is_file().then_some(local)
}

fn tools_required() -> bool {
    std::env::var_os("MAPLE_REQUIRE_TOOLS").is_some_and(|v| v == "1")
}

/// The shared skip/fail policy (D046): loud note by default (the test
/// returns without running the tool-dependent part), failure when the
/// gate requires the tools.
fn missing_tool(tool: &str, env_key: &str, local_rel: &str) {
    let note = format!(
        "SKIP-NOTE: {tool} not found (looked at {env_key}, PATH, {local_rel}); \
         this test is skipped unless MAPLE_REQUIRE_TOOLS=1 (the Maple gate sets it)"
    );
    if tools_required() {
        panic!("{note} — but MAPLE_REQUIRE_TOOLS=1, so the gate fails here");
    }
    eprintln!("{note}");
}

#[test]
fn roblox_target_boots_in_fake_datamodel() {
    let root = root();
    let example = root.join("examples/first-game/main.mple");
    assert!(example.is_file(), "example input present");
    let out = temp_dir("target");
    // Hermetic Rojo project with the same shape as the committed example
    // (Maple under ReplicatedStorage, Vendor a SIBLING of Maple — the
    // layout the emitted `script.Parent.Parent.Vendor...` requires
    // resolve against): relative $paths against this file's dir, so the
    // build output and the fake DataModel share one temp tree.
    let project = out.join("project.json");
    std::fs::write(
        &project,
        r#"{
  "name": "HermeticRobloxTarget",
  "tree": {
    "ReplicatedStorage": {
      "Maple": { "$path": "maple" },
      "Vendor": { "$path": "vendor" }
    }
  }
}
"#,
    )
    .unwrap();

    // The default target is roblox (O-23): instance requires via --rojo.
    let build = Command::new(env!("CARGO_BIN_EXE_maple"))
        .args(["build"])
        .arg(&example)
        .args(["-o"])
        .arg(&out)
        .args(["--rojo"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "roblox build: {}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    // (c) No file-path requires anywhere in the Roblox-target output.
    fn assert_no_file_requires(dir: &Path) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                assert_no_file_requires(&path);
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("luau") | Some("lua")
            ) {
                let text = std::fs::read_to_string(&path).unwrap();
                assert!(
                    !text.contains("require(\"."),
                    "file-path require in {:?}: {text}",
                    path
                );
            }
        }
    }
    assert_no_file_requires(&out);

    // (a) Boot it under Lune through the instance-require tree.
    let Some(lune) = lookup_tool("MAPLE_LUNE", "lune", "docs/MINT/tools/lune", &root) else {
        missing_tool("lune", "MAPLE_LUNE", "docs/MINT/tools/lune");
        return;
    };
    let harness = Command::new(&lune)
        .args(["run", "maple/codegen/roblox-harness.lua"])
        .current_dir(&root)
        .env("MAPLE_ROBOXY_OUT", &out)
        .env("MAPLE_ROBOXY_ROJO", &project)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&harness.stdout);
    let stderr = String::from_utf8_lossy(&harness.stderr);
    assert!(
        harness.status.success(),
        "roblox harness failed:\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}"
    );
    assert!(
        stdout.contains("roblox boot ok"),
        "harness did not reach the final marker:\n{stdout}\n{stderr}"
    );
}

#[test]
fn example_rojo_project_builds_with_rojo() {
    let root = root();
    let example = root.join("examples/first-game/main.mple");
    let project = root.join("examples/first-game/default.project.json");
    let out = root.join("examples/first-game/out");

    // Default Rojo discovery (`<input dir>/default.project.json`), no
    // --rojo flag: the layout the committed project file maps.
    let build = Command::new(env!("CARGO_BIN_EXE_maple"))
        .args(["build"])
        .arg(&example)
        .args(["-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "discovery build: {}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let Some(rojo) = lookup_tool("MAPLE_ROJO", "rojo", "docs/MINT/tools/rojo", &root) else {
        missing_tool("rojo", "MAPLE_ROJO", "docs/MINT/tools/rojo");
        return;
    };
    let rbxmx = temp_dir("rojo-build").join("first-game.rbxmx");
    let status = Command::new(&rojo)
        .args(["build"])
        .arg(&project)
        .args(["-o"])
        .arg(&rbxmx)
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "rojo build: {}{}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );
    let meta = std::fs::metadata(&rbxmx).expect("rbxmx written");
    assert!(meta.len() > 0, "rbxmx is empty");
    println!("rojo build ok: {} ({} bytes)", rbxmx.display(), meta.len());
}
