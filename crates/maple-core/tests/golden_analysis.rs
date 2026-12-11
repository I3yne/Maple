//! The 21 golden inputs are accepted Round 0 contracts: on the real
//! compiler's analyzer (R1-M3) they must produce zero diagnostics.
//! Differences here are either analyzer false positives or golden bugs —
//! both get reported before M5 (GOLDEN_DIFF.md owns M5 verdicts).

use std::path::{Path, PathBuf};

fn parse_chunks(input: &Path, source: &str) -> Vec<(String, String, maple_core::ast::File)> {
    let mut owned = Vec::new();
    let mut name = format!(
        "{}.mple",
        input.parent().unwrap_or(input).file_name().unwrap().to_string_lossy()
    );
    let mut lines: Vec<&str> = Vec::new();
    let mut flush = |name: &str, lines: &[&str], owned: &mut Vec<(String, String, maple_core::ast::File)>| {
        if lines.is_empty() {
            return;
        }
        let text = lines.join("\n");
        let file = maple_core::parser::parse(Path::new(name), &text)
            .unwrap_or_else(|e| panic!("{name}: parse failed: {:?}", e.0));
        owned.push((name.to_owned(), text, file));
    };
    for line in source.split('\n') {
        if line.starts_with("-- ==== FILE:") {
            flush(&name, &lines, &mut owned);
            name = line
                .trim_start_matches("-- ==== FILE:")
                .split_whitespace()
                .next()
                .unwrap_or("file.mple")
                .to_owned();
            lines = Vec::new();
        } else {
            lines.push(line);
        }
    }
    flush(&name, &lines, &mut owned);
    owned
}

#[test]
fn golden_projects_analyze_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut failures = Vec::new();
    let mut known = Vec::new();
    let mut projects = 0usize;
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("maple/golden"))
        .expect("golden dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let input = dir.join("input.mple");
        if !input.exists() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let source = std::fs::read_to_string(&input).expect("read input");
        let chunks = parse_chunks(&input, &source);
        let has_schedule_file = chunks.iter().any(|(chunk_name, _, file)| {
            chunk_name.contains("schedule")
                || matches!(file.body, maple_core::ast::FileBody::Schedule(_))
        });
        let files: Vec<maple_core::analyze::ProjectFile<'_>> = chunks
            .iter()
            .map(|(chunk_name, text, file)| maple_core::analyze::ProjectFile {
                path: chunk_name,
                source: text,
                file,
            })
            .collect();
        // Known findings, owned by M5's GOLDEN_DIFF:
        //  * MAPLE0501 — seven goldens have no @schedule file at all
        //    (their headers say "hand-written, not compiled"), and SPEC
        //    §6.1 makes an undeclared phase an error. M5 resolves each:
        //    add a schedule chunk to the golden, or overrule.
        //  * MAPLE0515 (warning) — golden 20 schedules `Rollback` on
        //    purpose (Q15 coverage, O-08); the warning is the designed
        //    behaviour (D006).
        for diagnostic in maple_core::analyze::analyze(&files).0 {
            let allowed = match diagnostic.code {
                "MAPLE0501" => !has_schedule_file,
                "MAPLE0515" => diagnostic.severity == maple_core::diagnostics::Severity::Warning,
                _ => false,
            };
            if !allowed {
                failures.push(format!(
                    "{name} [{}]: line {} {}: {}",
                    diagnostic.file, diagnostic.span.line, diagnostic.code, diagnostic.message
                ));
            } else {
                known.push(format!(
                    "{name} [{}]: line {} {} ({:?})",
                    diagnostic.file, diagnostic.span.line, diagnostic.code, diagnostic.severity
                ));
            }
        }
        projects += 1;
    }
    if !failures.is_empty() {
        panic!(
            "{} unexpected analyzer diagnostics on golden projects:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
    assert!(projects >= 21, "expected 21 golden projects, got {projects}");
    // The known findings must stay exactly the documented set: a new
    // diagnostic on a golden is never silently absorbed.
    let known_0501 = known.iter().filter(|k| k.contains("MAPLE0501")).count();
    let known_0515 = known.iter().filter(|k| k.contains("MAPLE0515")).count();
    assert_eq!(known_0501, 7, "seven schedule-less goldens, got:\n{}", known.join("\n"));
    assert_eq!(known_0515, 1, "only golden 20 schedules Rollback, got:\n{}", known.join("\n"));
}
