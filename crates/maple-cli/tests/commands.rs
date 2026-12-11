//! R1-M6 CLI smoke tests: every shipped command runs, exits with the
//! documented code, and the init -> check -> build -> map roundtrip
//! produces the D042 layout.

use std::path::{Path, PathBuf};
use std::process::Command;

fn maple() -> Command {
    Command::new(env!("CARGO_BIN_EXE_maple"))
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "maple-cli-test-{tag}-{}-{}",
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

#[test]
fn help_and_version_exit_zero() {
    let help = maple().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for command in ["build", "check", "init", "map", "explain"] {
        assert!(text.contains(command), "help lists {command}");
    }
    let version = maple().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(maple_core::VERSION));
}

#[test]
fn explain_still_works() {
    let ok = maple().args(["explain", "MAPLE0501"]).output().unwrap();
    assert!(ok.status.success());
    let bad = maple().args(["explain", "MAPLE9999"]).output().unwrap();
    assert!(!bad.status.success());
}

#[test]
fn init_check_build_map_roundtrip() {
    let dir = temp_dir("roundtrip");
    let init = maple().arg("init").arg(&dir).output().unwrap();
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    let main = dir.join("main.mple");
    assert!(main.is_file(), "main.mple written");

    // Re-init refuses to overwrite.
    let again = maple().arg("init").arg(&dir).output().unwrap();
    assert!(!again.status.success());

    let check = maple().arg("check").arg(&main).output().unwrap();
    assert!(
        check.status.success(),
        "check: {}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );

    let out = dir.join("out");
    let build = maple()
        .args(["build"])
        .arg(&main)
        .args(["-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "build: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    for file in [
        "maple/gen.luau",
        "maple/gen.luau.map.json",
        "maple/registry.luau",
        "maple/boot-server.luau",
        "maple/runtime/scheduler.luau",
        "vendor/jecs/src/jecs.luau",
    ] {
        assert!(out.join(file).is_file(), "missing {file}");
    }

    let map = maple()
        .arg("map")
        .arg(out.join("maple/gen.luau.map.json"))
        .arg("7")
        .output()
        .unwrap();
    assert!(
        map.status.success(),
        "map: {}",
        String::from_utf8_lossy(&map.stderr)
    );
    assert!(String::from_utf8_lossy(&map.stdout).contains("line 7"));
    let oob = maple()
        .arg("map")
        .arg(out.join("maple/gen.luau.map.json"))
        .arg("9999")
        .output()
        .unwrap();
    assert!(!oob.status.success(), "out-of-range line fails");
}

#[test]
fn check_reports_maple_errors() {
    let dir = temp_dir("broken");
    // A handler for a phase no schedule declares -> MAPLE0501.
    let main = dir.join("main.mple");
    std::fs::write(&main, "on Update()\n  print(\"x\")\nend\n").unwrap();
    let check = maple().arg("check").arg(&main).output().unwrap();
    assert!(!check.status.success(), "MAPLE0501 must fail check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
    assert!(text.contains("MAPLE0501"), "reports the code: {text}");
}

/// R1-M8: the Studio example must compile with the real `maple build`.
#[test]
fn studio_example_builds() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/first-game/main.mple");
    assert!(example.is_file(), "example input present: {:?}", example);
    let out = temp_dir("example");
    // The default target is roblox (O-23): it resolves instance requires
    // against a Rojo project, so this test points a temporary one at its
    // own out dir (the committed example project maps `examples/first-game/out`).
    let project = out.with_file_name("example.project.json");
    let esc = |p: &Path| p.display().to_string().replace('\\', "\\\\");
    std::fs::write(
        &project,
        format!(
            r#"{{
  "name": "Example",
  "tree": {{ "ReplicatedStorage": {{ "Maple": {{ "Vendor": {{ "$path": "{}" }}, "$path": "{}" }} }} }}
}}
"#,
            esc(&out.join("vendor")),
            esc(&out.join("maple"))
        ),
    )
    .unwrap();
    let build = maple()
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
        "example build: {}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    // Roblox target (O-23): the output carries no file-path requires.
    let roblox_gen = std::fs::read_to_string(out.join("maple/gen.luau")).unwrap();
    assert!(
        !roblox_gen.contains("require(\"."),
        "roblox gen has file-path requires: {roblox_gen}"
    );
    // D042 layout + the renamed Roblox tag from SPEC §8.2.
    assert!(out.join("maple/gen.luau").is_file());
    assert!(out.join("maple/boot-client.luau").is_file());
    let gen_src = std::fs::read_to_string(out.join("maple/gen.luau")).unwrap();
    assert!(gen_src.contains("bindTag(\"EnemyNPC\", opts.Enemy)"), "renamed @collection");
    assert!(gen_src.contains("sched:registerStartup(\"Startup\""), "startup hook");
    assert!(gen_src.contains("sched:declareEvent(\"PreRender\""), "PreRender schedule");
}

#[test]
fn unknown_command_fails() {
    let out = maple().arg("frobnicate").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[allow(dead_code)]
fn touch(path: &Path) {
    let _ = path;
}
