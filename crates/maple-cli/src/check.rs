//! `maple check` — analyze a project and report diagnostics (Q13).
//!
//! ```text
//! maple check <input.mple>
//! ```
//!
//! Two passes:
//! 1. Maple's analyzer (SPEC §13, MAPLE05xx) over the parsed chunks
//!    (`analyze::split_chunks` keeps file kinds per `-- ==== FILE:` name).
//! 2. The generated-code check: the project is emitted in memory, written
//!    to a temp dir, and `luau-lsp analyze` runs on `gen.luau`; every
//!    diagnostic it reports for the generated module is mapped back to
//!    the source line through the line model (O-12: lines never move, so
//!    the generated line *is* the source line; lines past the source use
//!    the map's `mapTo`). If `luau-lsp` is not on PATH (the CI gate has
//!    none), pass 2 is skipped with a note — pass 1 still decides the
//!    exit code.

use maple_core::analyze::{self, ProjectFile};
use maple_core::codegen::{self, EmitOptions};
use std::path::Path;
use std::process::Command;

pub fn run(input: &Path) -> Result<(), String> {
    let source = std::fs::read_to_string(input)
        .map_err(|e| format!("cannot read {}: {e}", input.display()))?;
    let chunks = analyze::split_chunks(input, &source);

    let files: Vec<ProjectFile<'_>> = chunks
        .iter()
        .map(|(name, text, file)| ProjectFile {
            path: name,
            source: text,
            file,
        })
        .collect();

    let mut errors = 0usize;
    let mut warnings = 0usize;
    // One analyze pass over ALL chunks: schedules, worlds, and handlers
    // see each other (MAPLE0501's "declared in the schedule file" is a
    // cross-file check).
    for d in analyze::analyze(&files).0 {
        if d.severity == maple_core::diagnostics::Severity::Error {
            errors += 1;
        } else {
            warnings += 1;
        }
        let text = chunks
            .iter()
            .find(|(name, _, _)| *name == d.file)
            .map(|(_, text, _)| text.as_str())
            .unwrap_or(&source);
        println!("{}", d.render(text));
    }

    match generated_check(input, &source) {
        Ok((gen_errors, gen_warnings)) => {
            errors += gen_errors;
            warnings += gen_warnings;
        }
        Err(skip) => eprintln!("note: {skip}"),
    }

    if errors > 0 {
        Err(format!("{errors} error(s), {warnings} warning(s)"))
    } else {
        println!("ok: no errors ({warnings} warning(s))");
        Ok(())
    }
}

/// Emit in memory, write to a temp dir, run `luau-lsp analyze` on
/// `gen.luau`, and map each diagnostic back to the source line (Q13).
fn generated_check(input: &Path, source: &str) -> Result<(usize, usize), String> {
    let tree = codegen::parse_project(source, input)
        .map_err(|d| {
            d.0.iter()
                .map(|d| d.render(source))
                .collect::<Vec<_>>()
                .join("\n")
        })?;
    let opts = EmitOptions {
        display_path: input.display().to_string(),
        runtime_prefix: "./runtime".into(),
        ..Default::default()
    };
    let result = codegen::emit_project(&tree, source, &opts).map_err(|d| {
        d.0.iter()
            .map(|d| d.render(source))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let source_map = maple_core::sourcemap::build_source_map(
        &opts.display_path,
        source,
        &result.output,
        result.remap,
        "Gen",
    );

    let temp = std::env::temp_dir().join(format!("maple-check-{}", std::process::id()));
    let maple = temp.join("maple");
    std::fs::create_dir_all(&maple).map_err(|e| e.to_string())?;
    std::fs::write(maple.join("gen.luau"), &result.output).map_err(|e| e.to_string())?;
    let _ = maple_core::runtime_assets::write_runtime_assets(&temp);

    let output = match Command::new("luau-lsp")
        .arg("analyze")
        .arg(maple.join("gen.luau"))
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&temp);
            return Err(format!(
                "luau-lsp not available ({e}); skipped the generated-code check"
            ));
        }
    };

    let line_count = source_map.line_count;
    let mut errors = 0usize;
    let mut warnings = 0usize;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    for raw in stdout.lines().chain(stderr.lines()) {
        // `<path>(<line>,<col>): <Severity>: <message>`
        let Some(open) = raw.rfind('(') else { continue };
        let Some(close) = raw[open..].find(')') else { continue };
        let head = &raw[..open];
        let inner = &raw[open + 1..open + close];
        let Some((gen_line, _col)) = inner.split_once(',') else { continue };
        let Ok(gen_line) = gen_line.trim().parse::<usize>() else { continue };
        // Only the generated module (Q13); runtime diagnostics are out
        // of scope for source mapping.
        if !head.ends_with("gen.luau") {
            continue;
        }
        // `raw[open+close+1..]` starts right after `)`, i.e. `": Severity: …"`.
        let tail = raw[open + close + 1..].trim_start_matches(':').trim();
        let (severity, message) = tail
            .split_once(':')
            .map(|(s, m)| (s.trim(), m.trim()))
            .unwrap_or((tail, tail));
        // O-12: lines never move — a generated line within the source is
        // that source line; lines past it are generated (mapTo).
        let src_line = if gen_line <= line_count {
            gen_line
        } else {
            source_map
                .generated
                .iter()
                .find(|r| gen_line >= r.start && gen_line <= r.end)
                .map(|r| r.map_to)
                .unwrap_or(1)
        };
        if severity.contains("Error") {
            errors += 1;
        } else {
            warnings += 1;
        }
        println!(
            "{}({src_line}): luau: {message}",
            maple_core::paths::display_path(input)
        );
    }
    let _ = std::fs::remove_dir_all(&temp);
    Ok((errors, warnings))
}
