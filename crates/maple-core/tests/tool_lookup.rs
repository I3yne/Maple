//! D046 regression tests: the tool-lookup order and the
//! skip-versus-fail policy of `tests/common/mod.rs`.
//!
//! These run everywhere — including CI rust jobs with no Lune — because
//! they only exercise the pure decision functions.

mod common;

use common::{outcome, resolve, tools_required_from, Lune};
use std::ffi::OsStr;
use std::path::PathBuf;

#[test]
fn env_var_beats_path_and_local() {
    let got = resolve(
        Some("/env/lune".into()),
        Some("/path/lune".into()),
        Some("/local/lune".into()),
    );
    assert_eq!(got, Some(PathBuf::from("/env/lune")));
}

#[test]
fn path_beats_local_install() {
    let got = resolve(None, Some("/path/lune".into()), Some("/local/lune".into()));
    assert_eq!(got, Some(PathBuf::from("/path/lune")));
}

#[test]
fn local_install_is_the_last_resort() {
    let got = resolve(None, None, Some("/local/lune".into()));
    assert_eq!(got, Some(PathBuf::from("/local/lune")));
}

#[test]
fn nothing_found_is_none() {
    assert_eq!(resolve(None, None, None), None);
}

#[test]
fn require_flag_is_exact_match_only() {
    assert!(!tools_required_from(None));
    assert!(tools_required_from(Some(OsStr::new("1"))));
    assert!(!tools_required_from(Some(OsStr::new("0"))));
    assert!(!tools_required_from(Some(OsStr::new(""))));
    assert!(!tools_required_from(Some(OsStr::new("true"))));
}

#[test]
fn found_tool_is_always_used() {
    match outcome(Some(PathBuf::from("/lune")), false) {
        Lune::Found(p) => assert_eq!(p, PathBuf::from("/lune")),
        _ => panic!("found tool must run, got skip/missing branch"),
    }
    match outcome(Some(PathBuf::from("/lune")), true) {
        Lune::Found(p) => assert_eq!(p, PathBuf::from("/lune")),
        _ => panic!("found tool must run even when required, got other branch"),
    }
}

#[test]
fn missing_tool_skips_by_default_with_loud_note() {
    match outcome(None, false) {
        Lune::Skip(msg) => {
            assert!(msg.starts_with("SKIP:"), "note must be loud: {msg}");
            assert!(msg.contains("MAPLE_REQUIRE_TOOLS"), "note must say how to enforce: {msg}");
        }
        _ => panic!("missing tool without MAPLE_REQUIRE_TOOLS must skip"),
    }
}

#[test]
fn missing_tool_fails_when_required() {
    match outcome(None, true) {
        Lune::Missing(msg) => {
            assert!(msg.contains("MAPLE_REQUIRE_TOOLS=1"), "must cite the flag: {msg}");
            assert!(msg.contains("scripts/check-all.sh"), "must cite the gate: {msg}");
        }
        _ => panic!("missing tool with MAPLE_REQUIRE_TOOLS=1 must fail"),
    }
}
