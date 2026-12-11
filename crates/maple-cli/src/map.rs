//! `maple map` — print the generated -> source map (D040, Q13).
//!
//! ```text
//! maple map <gen.luau.map.json> <line>
//! ```
//!
//! Reports where a generated line comes from. Under O-12 lines never
//! move: a line within the source's line count maps to itself (the
//! `remap` pairs mark rewritten lines); lines past it belong to a
//! generated range and report that range's `mapTo` line.

use maple_core::sourcemap::SourceMap;
use std::path::Path;

pub fn run(map_path: &Path, line: usize) -> Result<(), String> {
    let text = std::fs::read_to_string(map_path)
        .map_err(|e| format!("cannot read {}: {e}", map_path.display()))?;
    let map: SourceMap =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", map_path.display()))?;

    if line == 0 {
        return Err("lines are 1-based; pass a line >= 1".into());
    }
    if line <= map.line_count {
        let rewritten = map.remap.iter().any(|(out, _)| *out == line);
        println!(
            "line {line} -> {} line {}{}",
            map.source,
            line,
            if rewritten { " (rewritten)" } else { "" }
        );
        return Ok(());
    }
    if let Some(range) = map.generated.iter().find(|r| line >= r.start && line <= r.end) {
        println!(
            "line {line} is generated ({}, maps to {} line {})",
            range.reference, map.source, range.map_to
        );
        return Ok(());
    }
    Err(format!(
        "line {line} is past the end of the map ({} lines)",
        map.line_count.max(
            map.generated
                .iter()
                .map(|r| r.end)
                .max()
                .unwrap_or(map.line_count)
        )
    ))
}
