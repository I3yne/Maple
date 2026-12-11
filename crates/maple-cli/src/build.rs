//! `maple build` — compile a Maple project to the D042 layout.
//!
//! ```text
//! maple build <input.mple> [-o <out-dir>]
//! ```
//!
//! Writes `<out>/maple/gen.luau` (+ `.map.json`), the registry module,
//! boot modules for the sides the project uses, and the runtime assets
//! (`<out>/maple/runtime/*` + `<out>/vendor/jecs/*`, D041).

use maple_core::codegen::{self, EmitOptions};
use std::path::Path;

/// Render diagnostics for the terminal (each with its source line).
pub fn render_diagnostics(diags: &maple_core::diagnostics::Diagnostics, source: &str) -> String {
    diags
        .0
        .iter()
        .map(|d| d.render(source))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn run(input: &Path, out_dir: &Path) -> Result<(), String> {
    let source = std::fs::read_to_string(input)
        .map_err(|e| format!("cannot read {}: {e}", input.display()))?;
    let tree = codegen::parse_project(&source, input)
        .map_err(|d| render_diagnostics(&d, &source))?;
    let opts = EmitOptions {
        display_path: input.display().to_string(),
        // gen/registry/boots live in `<out>/maple/`, runtime beside them.
        runtime_prefix: "./runtime".into(),
    };
    let result = codegen::emit_project(&tree, &source, &opts)
        .map_err(|d| render_diagnostics(&d, &source))?;

    let maple = out_dir.join("maple");
    std::fs::create_dir_all(&maple)
        .map_err(|e| format!("cannot create {}: {e}", maple.display()))?;

    let gen_path = maple.join("gen.luau");
    std::fs::write(&gen_path, &result.output)
        .map_err(|e| format!("write {}: {e}", gen_path.display()))?;
    let source_map = maple_core::sourcemap::build_source_map(
        &opts.display_path,
        &source,
        &result.output,
        result.remap,
        "Gen",
    );
    let map_path = maple.join("gen.luau.map.json");
    maple_core::sourcemap::write_source_map(&map_path, &source_map)
        .map_err(|e| format!("write {}: {e}", map_path.display()))?;

    let registry = maple.join("registry.luau");
    std::fs::write(&registry, codegen::emit_registry_module(&tree, &opts))
        .map_err(|e| format!("write {}: {e}", registry.display()))?;

    let mut boots = 0;
    for (name, content) in codegen::emit_boot_modules(&tree, &opts) {
        let path = maple.join(name);
        std::fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
        boots += 1;
    }

    let assets =
        maple_core::runtime_assets::write_runtime_assets(out_dir).map_err(|e| e.to_string())?;

    println!(
        "maple build: {} -> {}",
        input.display(),
        out_dir.display()
    );
    println!(
        "  maple/gen.luau (+ map), maple/registry.luau, {boots} boot module(s), {assets} runtime assets"
    );
    Ok(())
}
