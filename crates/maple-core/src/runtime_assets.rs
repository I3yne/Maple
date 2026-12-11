//! Runtime dependency closure (D041). The Maple runtime and the vendored
//! jecs source are bundled into the compiler so `maple build` can ship a
//! runnable tree outside this checkout; bytes are unchanged.
use std::io;
use std::path::Path;

/// Files written into the build output, paths relative to the output root.
/// Layout (D041): `maple/runtime/*.luau` + `maple/{gen,registry,boot-*}.luau`
/// + `vendor/jecs/src/jecs.luau` — the same shape as this repository, so the
/// runtime's own `require("../../vendor/jecs/src/jecs")` resolves inside the
/// output too (from `maple/runtime/` two levels up is the output root).
fn source(name: &str) -> Option<&'static str> {
    Some(match name {
        "maple/runtime/scheduler.luau" => {
            include_str!("../../../maple/runtime/scheduler.luau")
        }
        "maple/runtime/events.luau" => include_str!("../../../maple/runtime/events.luau"),
        "maple/runtime/binding.luau" => include_str!("../../../maple/runtime/binding.luau"),
        "maple/runtime/observer.luau" => include_str!("../../../maple/runtime/observer.luau"),
        "vendor/jecs/src/jecs.luau" => include_str!("../../../vendor/jecs/src/jecs.luau"),
        _ => return None,
    })
}

/// All bundled runtime files as `(relative path, bytes)` in a stable order.
/// Test files under `maple/runtime/tests/` are deliberately excluded.
pub fn collect() -> Vec<(String, Vec<u8>)> {
    [
        "maple/runtime/scheduler.luau",
        "maple/runtime/events.luau",
        "maple/runtime/binding.luau",
        "maple/runtime/observer.luau",
        "vendor/jecs/src/jecs.luau",
    ]
    .iter()
    .map(|name| {
        let bytes = source(name)
            .expect("bundled runtime module present")
            .as_bytes()
            .to_vec();
        ((*name).to_string(), bytes)
    })
    .collect()
}

/// Write the runtime closure into `out_dir`, creating directories.
/// Returns the number of files written.
pub fn write_runtime_assets(out_dir: &Path) -> io::Result<usize> {
    let mut count = 0;
    for (rel, bytes) in collect() {
        let path = out_dir.join(&rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, &bytes)?;
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundles_five_files_in_layout_order() {
        let files = collect();
        assert_eq!(files.len(), 5);
        assert_eq!(files[0].0, "maple/runtime/scheduler.luau");
        assert_eq!(files[4].0, "vendor/jecs/src/jecs.luau");
        // jecs bytes unchanged (D041: vendor bytes are unchanged).
        let on_disk =
            std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../vendor/jecs/src/jecs.luau"))
                .unwrap();
        assert_eq!(files[4].1, on_disk);
        // The runtime's own jecs require must resolve from `maple/runtime/`
        // inside the output (two levels up = output root).
        let binding = String::from_utf8(files[2].1.clone()).unwrap();
        assert!(binding.contains("require(\"../../vendor/jecs/src/jecs\")"));
    }

    #[test]
    fn writes_into_output_tree() {
        let dir = std::env::temp_dir().join(format!("maple-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let n = write_runtime_assets(&dir).unwrap();
        assert_eq!(n, 5);
        assert!(dir.join("maple/runtime/scheduler.luau").is_file());
        assert!(dir.join("vendor/jecs/src/jecs.luau").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
