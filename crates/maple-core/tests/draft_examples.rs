//! R1-M2 acceptance: every SPEC_DRAFT_v2.md example block parses (SPEC §16
//! example-coverage list), plus the negative cases the syntax stage owns.
//!
//! The fixtures are extracted from `docs/maple/SPEC_DRAFT_v2.md` by the
//! session that created them (see PROGRESS.md); `manifest.txt` lists them.

use std::path::{Path, PathBuf};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/draft")
}

#[test]
fn every_draft_example_parses() {
    let dir = fixture_dir();
    let manifest = std::fs::read_to_string(dir.join("manifest.txt")).expect("manifest");
    let mut parsed = 0usize;
    for name in manifest.lines().filter(|line| !line.trim().is_empty()) {
        let path = dir.join(name);
        let source = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("read {name}"));
        match maple_core::parser::parse(Path::new(name), &source) {
            Ok(_) => parsed += 1,
            Err(errors) => {
                let detail = errors
                    .0
                    .iter()
                    .map(|d| format!("{}:{} {}: {}", name, d.span.line, d.code, d.message))
                    .collect::<Vec<_>>()
                    .join("\n");
                panic!("fixture {name} failed to parse:\n{detail}");
            }
        }
    }
    // The draft has 23 example blocks; losing one silently is a regression.
    assert_eq!(parsed, 23, "all draft example blocks must parse");
}

#[test]
fn negative_invalid_token() {
    let err = maple_core::parser::parse(Path::new("neg.mple"), "local s = \"oops\n")
        .expect_err("unterminated string must fail");
    assert_eq!(err.0[0].code, "MAPLE0101");
}

#[test]
fn negative_single_line_body_without_comma() {
    // Draft §2.4 marks `entity barrel { Health = 50 Position = {} }` as
    // failing the §1.3 comma rule.
    let err = maple_core::parser::parse(
        Path::new("neg.mple"),
        "entity barrel { Health = 50 Position = {} }\n",
    )
    .expect_err("missing comma must fail");
    assert_eq!(err.0[0].code, "MAPLE0102");
    assert!(err.0[0].message.contains("comma"), "{}", err.0[0].message);
}

#[test]
fn negative_binary_operator_in_query_body() {
    // SPEC §16 lexing rule: no binary operators inside a query body.
    let err = maple_core::parser::parse(Path::new("neg.mple"), "query q { Position + Velocity }\n")
        .expect_err("operator in query body must fail");
    assert_eq!(err.0[0].code, "MAPLE0102");
}

#[test]
fn negative_missing_end() {
    let err = maple_core::parser::parse(
        Path::new("neg.mple"),
        "on Update(dt)\n\tprint(dt)\n",
    )
    .expect_err("missing end must fail");
    assert_eq!(err.0[0].code, "MAPLE0102");
    assert!(err.0[0].message.contains("end"), "{}", err.0[0].message);
}

#[test]
fn negative_nesting_guard() {
    // MAPLE0004 (D038): deeper than the parser's nesting limit.
    let depth = maple_core::lexer::MAX_NESTING + 1;
    let source = format!(
        "local x = {}1{}\n",
        "(".repeat(depth),
        ")".repeat(depth)
    );
    let err = maple_core::parser::parse(Path::new("neg.mple"), &source)
        .expect_err("deep nesting must fail");
    assert_eq!(err.0[0].code, "MAPLE0004");
}

#[test]
fn golden_inputs_parse_too() {
    // Not an R1-M2 acceptance item, but M5 compiles these on the real
    // compiler: catching parser gaps now is cheaper than in M5.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut ok = 0usize;
    let mut failures = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(root.join("maple/golden"))
        .expect("golden dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    paths.sort();
    for dir in paths {
        let input = dir.join("input.mple");
        if !input.exists() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let source = std::fs::read_to_string(&input).expect("read input");
        // Golden inputs hold several virtual files separated by
        // `-- ==== FILE: name.mple ... ====` markers (Round 0 format).
        let mut chunks: Vec<(String, String)> = Vec::new();
        let mut current_name = format!("{name}.mple");
        let mut current_lines: Vec<&str> = Vec::new();
        for line in source.split('\n') {
            if line.starts_with("-- ==== FILE:") {
                if !current_lines.is_empty() {
                    chunks.push((current_name.clone(), current_lines.join("\n")));
                }
                current_name = line
                    .trim_start_matches("-- ==== FILE:")
                    .split_whitespace()
                    .next()
                    .unwrap_or("file.mple")
                    .to_owned();
                current_lines = Vec::new();
            } else {
                current_lines.push(line);
            }
        }
        if !current_lines.is_empty() {
            chunks.push((current_name, current_lines.join("\n")));
        }
        let mut all_ok = true;
        for (chunk_name, chunk) in &chunks {
            if let Err(errors) =
                maple_core::parser::parse(Path::new(chunk_name), chunk)
            {
                let first = &errors.0[0];
                failures.push(format!(
                    "{name} [{chunk_name}]: line {} {}: {}",
                    first.span.line, first.code, first.message
                ));
                all_ok = false;
            }
        }
        if all_ok {
            ok += 1;
        }
    }
    if !failures.is_empty() {
        panic!("{} golden inputs failed to parse:\n{}", failures.len(), failures.join("\n"));
    }
    assert!(ok >= 21, "expected at least 21 golden inputs, parsed {ok}");
}
