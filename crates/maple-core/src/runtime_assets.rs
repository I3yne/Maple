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
        "maple/runtime/Signal.luau" => include_str!("../../../maple/runtime/Signal.luau"),
        "vendor/jecs/src/jecs.luau" => include_str!("../../../vendor/jecs/src/jecs.luau"),
        // SignalPlus (I-06): Signal.luau requires it two levels up, the
        // same shape as the repo (`vendor/signalplus/source/init.luau`).
        "vendor/signalplus/source/init.luau" => {
            include_str!("../../../vendor/signalplus/source/init.luau")
        }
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
        "maple/runtime/Signal.luau",
        "vendor/jecs/src/jecs.luau",
        "vendor/signalplus/source/init.luau",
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
    fn bundles_seven_files_in_layout_order() {
        let files = collect();
        assert_eq!(files.len(), 7);
        assert_eq!(files[0].0, "maple/runtime/scheduler.luau");
        assert_eq!(files[4].0, "maple/runtime/Signal.luau");
        assert_eq!(files[5].0, "vendor/jecs/src/jecs.luau");
        assert_eq!(files[6].0, "vendor/signalplus/source/init.luau");
        // Vendored bytes unchanged (D041/D044: vendor bytes are unchanged).
        let jecs = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../vendor/jecs/src/jecs.luau"
        ))
        .unwrap();
        assert_eq!(files[5].1, jecs);
        let signalplus = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../vendor/signalplus/source/init.luau"
        ))
        .unwrap();
        assert_eq!(files[6].1, signalplus);
        // Signal.luau's SignalPlus require must resolve from
        // `maple/runtime/` inside the output (two levels up = output
        // root, D044). The runtime's former binding/observer jecs
        // requires were removed in R1b-M3: `luau-lsp analyze` flagged
        // them ImportUnused (the modules take the world as a parameter),
        // and the generated gen/registry/boots still require jecs
        // themselves — the vendored bytes above are what they resolve to.
        let signal = String::from_utf8(files[4].1.clone()).unwrap();
        assert!(signal.contains("require(\"../../vendor/signalplus/source\")"));
    }

    #[test]
    fn writes_into_output_tree() {
        let dir = std::env::temp_dir().join(format!("maple-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let n = write_runtime_assets(&dir).unwrap();
        assert_eq!(n, 7);
        assert!(dir.join("maple/runtime/scheduler.luau").is_file());
        assert!(dir.join("maple/runtime/Signal.luau").is_file());
        assert!(dir.join("vendor/jecs/src/jecs.luau").is_file());
        assert!(dir.join("vendor/signalplus/source/init.luau").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
