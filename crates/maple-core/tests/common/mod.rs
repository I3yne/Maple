//! Shared external-tool discovery for Maple's integration tests (D046).
//!
//! Lookup order for lune: `MAPLE_LUNE` env var, then `PATH`, then the
//! known local install paths. What happens when the tool is missing is
//! a policy decision, not an accident:
//!
//! * default (plain `cargo test`, e.g. the CI rust jobs that never
//!   install Lune): the lune-dependent part **skips with a loud note**,
//!   so those jobs stay green;
//! * `MAPLE_REQUIRE_TOOLS=1` (set by `scripts/check-all.sh`, the Maple
//!   gate): a missing tool is a **failure** — the gate must never skip
//!   the checks it exists to run.
//!
//! The pure helpers (`resolve`, `outcome`, `tools_required_from`) are
//! unit-tested by `tests/tool_lookup.rs` without touching the real
//! environment. Dead-code allowances: each integration-test binary uses
//! only part of this module.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// Pure lookup order: env var, then PATH, then local install paths.
pub fn resolve(
    env_lune: Option<String>,
    path_lune: Option<PathBuf>,
    local_lune: Option<PathBuf>,
) -> Option<PathBuf> {
    env_lune.map(PathBuf::from).or(path_lune).or(local_lune)
}

/// Search `command` on `PATH` (`.exe` suffix tried as well, for the
/// Windows CI job).
pub fn which(command: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .find_map(|dir| {
            let plain = dir.join(command);
            if plain.is_file() {
                return Some(plain);
            }
            let exe = dir.join(format!("{command}.exe"));
            exe.is_file().then_some(exe)
        })
}

/// Known local install paths: Mint's pinned tool dir
/// (`docs/MINT/scripts/setup-tools.sh`) and the repo-root `tools/` dir
/// the Zed CI job fetches into.
pub fn local_lune_paths(root: &Path) -> Vec<PathBuf> {
    vec![
        root.join("docs/MINT/tools/lune"),
        root.join("tools/lune"),
    ]
}

pub fn find_lune(root: &Path) -> Option<PathBuf> {
    let env_lune = std::env::var_os("MAPLE_LUNE").map(|v| v.to_string_lossy().into_owned());
    let local = local_lune_paths(root).into_iter().find(|p| p.is_file());
    resolve(env_lune, which("lune"), local)
}

/// `MAPLE_REQUIRE_TOOLS` counts as "required" only when it is exactly `1`.
pub fn tools_required_from(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v == "1")
}

pub fn tools_required() -> bool {
    tools_required_from(std::env::var_os("MAPLE_REQUIRE_TOOLS").as_deref())
}

/// What a test should do about lune, given whether it was found and
/// whether tools are required. Pure, so every branch is unit-tested.
pub enum Lune {
    Found(PathBuf),
    Skip(String),
    Missing(String),
}

pub const LUNE_LOOKUP_HELP: &str =
    "lune not found (lookup: $MAPLE_LUNE, then PATH, then docs/MINT/tools/lune, then tools/lune) \
     — run docs/MINT/scripts/setup-tools.sh or put lune on PATH";

pub fn outcome(found: Option<PathBuf>, required: bool) -> Lune {
    match found {
        Some(path) => Lune::Found(path),
        None if required => Lune::Missing(format!(
            "{LUNE_LOOKUP_HELP}; MAPLE_REQUIRE_TOOLS=1 is set (scripts/check-all.sh), so this test cannot skip"
        )),
        None => Lune::Skip(format!(
            "SKIP: {LUNE_LOOKUP_HELP}; set MAPLE_REQUIRE_TOOLS=1 to make this test mandatory"
        )),
    }
}

pub fn require_lune(root: &Path) -> Lune {
    outcome(find_lune(root), tools_required())
}
