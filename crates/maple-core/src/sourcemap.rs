//! Line-preserving generated-to-source maps (D040). Every output line
//! corresponds to one input line (O-12), so the map records which whole
//! lines were rewritten and which lines are generated past the source.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceMap {
    pub source: String,
    pub version: u32,
    pub line_count: usize,
    /// Whole-line rewrites: `[outLine, srcLine]` (identity pairs — lines
    /// never move under O-12; the pair records that the line was edited).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub remap: Vec<(usize, usize)>,
    /// Lines past the end of the source (the postlude and spilled tails).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub generated: Vec<GeneratedRange>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneratedRange {
    pub start: usize,
    pub end: usize,
    pub reference: String,
    #[serde(rename = "mapTo")]
    pub map_to: usize,
}

/// Build the map for one emitted module. `remap` comes from
/// [`crate::codegen::EmitResult`]; generated ranges cover every line past
/// the source's line count, blamed on line 1 of the source (Mint's
/// `sourcemap.rs:95-100` pattern).
pub fn build_source_map(
    source_path: &str,
    source: &str,
    output: &str,
    remap: Vec<(usize, usize)>,
    reference: &str,
) -> SourceMap {
    let line_count = source.lines().count();
    let out_lines = output.lines().count();
    let generated = if out_lines > line_count {
        vec![GeneratedRange {
            start: line_count + 1,
            end: out_lines,
            reference: reference.to_string(),
            map_to: 1,
        }]
    } else {
        Vec::new()
    };
    SourceMap {
        source: source_path.to_string(),
        version: 1,
        line_count,
        remap,
        generated,
    }
}

/// Write `<file>.map.json` next to the module (consumed by `maple map`
/// in M6).
pub fn write_source_map(path: &Path, map: &SourceMap) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(map)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_shape_matches_d040() {
        let source = "a\nb\nc\n";
        let output = "A\nb\nC\nend)\nreturn Gen\n";
        let map = build_source_map("x.mple", source, output, vec![(1, 1), (3, 3)], "Gen");
        let json = serde_json::to_string(&map).unwrap();
        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"lineCount\":3"));
        assert!(json.contains("\"remap\":[[1,1],[3,3]]"));
        assert!(json.contains("\"start\":4"));
        assert!(json.contains("\"end\":5"));
        assert!(json.contains("\"reference\":\"Gen\""));
        assert!(json.contains("\"mapTo\":1"));
    }

    #[test]
    fn no_generated_range_when_output_fits() {
        let map = build_source_map("x.mple", "a\nb\n", "A\nb\n", vec![], "Gen");
        assert!(map.generated.is_empty());
        assert_eq!(map.line_count, 2);
    }
}
