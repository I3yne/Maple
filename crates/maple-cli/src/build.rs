//! `maple build` — the one build entry point (SPEC-5.1). The default
//! target is **Roblox** (O-23): generated modules and the runtime find
//! each other through Roblox instance requires resolved against the
//! input's Rojo project (D048), with the runtime/vendor require strings
//! rewritten at build time (D049). `--target lune` keeps the
//! self-contained file-path output the goldens, the gate and the
//! headless tests use.
use maple_core::codegen::{self, BuildTarget, EmitOptions};
use maple_core::rojo::RojoMap;
use std::path::{Path, PathBuf};

/// Render diagnostics for the terminal (each with its source line).
pub fn render_diagnostics(diags: &maple_core::diagnostics::Diagnostics, source: &str) -> String {
    diags
        .0
        .iter()
        .map(|d| d.render(source))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Run `maple build <input> [-o out] [--target roblox|lune] [--rojo project.json]`.
///
/// `maple build <file>` writes `out/` next to the input (D042); `-o`
/// overrides that for tests and scripts. The default target is Roblox
/// (O-23): it needs the input's `default.project.json` (or an explicit
/// `--rojo`) to map the output into the DataModel.
pub fn run(
    input: &Path,
    out_dir: &Path,
    target: BuildTarget,
    rojo_flag: Option<&Path>,
) -> Result<(), String> {
    let source = std::fs::read_to_string(input)
        .map_err(|e| format!("cannot read {}: {e}", input.display()))?;
    let tree = codegen::parse_project(&source, input)
        .map_err(|d| render_diagnostics(&d, &source))?;

    // Roblox target (D048): resolve the Rojo project — explicit flag,
    // else `<input dir>/default.project.json` (SPEC-7.2).
    let rojo = match target {
        BuildTarget::Roblox => {
            let project = match rojo_flag {
                Some(p) => p.to_path_buf(),
                None => input
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join("default.project.json"),
            };
            if !project.is_file() {
                return Err(format!(
                    "Roblox target (default) needs a Rojo project: {} not found —\n\
                     add default.project.json next to the input (see `maple init`),\n\
                     pass --rojo <project.json>, or build with --target lune",
                    project.display()
                ));
            }
            Some(RojoMap::load(&project)?)
        }
        BuildTarget::Lune => None,
    };

    // gen/registry/boots live in `<out>/maple/`, runtime beside them.
    let opts = EmitOptions {
        display_path: input.display().to_string(),
        runtime_prefix: "./runtime".into(),
        target,
        rojo,
        out_dir: Some(out_dir.to_path_buf()),
        ..Default::default()
    };
    let result = codegen::emit_project(&tree, &source, &opts)
        .map_err(|d| render_diagnostics(&d, &source))?;
    let registry_content = codegen::emit_registry_module(&tree, &opts);
    let boots_content = codegen::emit_boot_modules(&tree, &opts);
    // Require failures collected during emission (D048): fail before any
    // file is written so a broken Rojo map never leaves a partial out/.
    let errors = opts.take_errors();
    if !errors.is_empty() {
        return Err(format!(
            "require resolution failed ({}):\n  {}",
            errors.len(),
            errors.join("\n  ")
        ));
    }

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
    std::fs::write(&registry, &registry_content)
        .map_err(|e| format!("write {}: {e}", registry.display()))?;

    let mut boots = 0;
    for (name, content) in boots_content {
        let path = maple.join(&name);
        std::fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
        boots += 1;
    }

    let assets = maple_core::runtime_assets::write_runtime_assets(out_dir)
        .map_err(|e| e.to_string())?;

    // Roblox target (D049): rewrite the copied runtime/vendor file-path
    // requires to instance requires; gen/registry/boots are already
    // instance-shaped from emission.
    if opts.target == BuildTarget::Roblox {
        rewrite_output_requires(out_dir, &opts)?;
        let errors = opts.take_errors();
        if !errors.is_empty() {
            return Err(format!(
                "require resolution failed ({}):\n  {}",
                errors.len(),
                errors.join("\n  ")
            ));
        }
    }

    println!(
        "maple build ({} target): {} -> {}",
        match opts.target {
            BuildTarget::Roblox => "roblox",
            BuildTarget::Lune => "lune",
        },
        input.display(),
        out_dir.display()
    );
    println!(
        "  maple/gen.luau (+ map), maple/registry.luau, {boots} boot module(s), {assets} runtime assets"
    );
    Ok(())
}

/// Rewrite file-path `require("...")` literals in the written output to
/// instance requires (Roblox target, D049). Emitted gen/registry/boots
/// carry instance requires already; the copied runtime and vendor files
/// keep their repository-relative strings (the repository bytes stay
/// Lune-shaped) — those are what Roblox cannot resolve.
fn rewrite_output_requires(out_dir: &Path, opts: &EmitOptions) -> Result<(), String> {
    let mut files = Vec::new();
    collect_luau(out_dir, &mut files)?;
    for file in files {
        let text = std::fs::read_to_string(&file)
            .map_err(|e| format!("maple build: read {}: {e}", file.display()))?;
        if !text.contains("require(\".") && !text.contains("require(\"/") {
            continue;
        }
        let from_rel = file
            .strip_prefix(out_dir)
            .map_err(|_| format!("internal: {} outside out_dir", file.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(idx) = rest.find("require(\"") {
            let head = &rest[..idx];
            let after = &rest[idx + "require(\"".len()..];
            let Some(end) = after.find('"') else {
                out.push_str(rest);
                rest = "";
                break;
            };
            let arg = &after[..end];
            if arg.starts_with('.') || arg.starts_with('/') {
                let file_dir = file.parent().unwrap_or(out_dir);
                match resolve_module(file_dir, arg) {
                    Some(to_abs) => {
                        let to_rel = to_abs
                            .strip_prefix(out_dir)
                            .map_err(|_| format!("internal: {arg} resolves outside out_dir"))?
                            .to_string_lossy()
                            .replace('\\', "/");
                        let new = opts.require(&from_rel, &to_rel, "");
                        out.push_str(head);
                        out.push_str(&new);
                        // The replacement is a full `require(...)` call:
                        // consume the original call's closing paren too.
                        let mut next = &after[end + 1..];
                        if next.starts_with(')') {
                            next = &next[1..];
                        }
                        rest = next;
                        continue;
                    }
                    None => {
                        // Not a module file (or outside the output): keep
                        // the string; mapped modules are what matter here.
                        out.push_str(head);
                        out.push_str("require(\"");
                        out.push_str(arg);
                        out.push('"');
                    }
                }
            } else {
                out.push_str(head);
                out.push_str("require(\"");
                out.push_str(arg);
                out.push('"');
            }
            rest = &after[end + 1..];
        }
        out.push_str(rest);
        std::fs::write(&file, out)
            .map_err(|e| format!("maple build: write {}: {e}", file.display()))?;
    }
    Ok(())
}

/// Resolve a file-path require argument to a real file under the output:
/// `<arg>.luau`, `<arg>.lua`, or `<arg>/init.luau` (Rojo module rules).
fn resolve_module(from_dir: &Path, arg: &str) -> Option<PathBuf> {
    let base = from_dir.join(arg);
    for candidate in [
        base.with_extension("luau"),
        base.with_extension("lua"),
        base.join("init.luau"),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Collect every `.luau`/`.lua` file under `dir` (maple/ + vendor/).
fn collect_luau(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("maple build: read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("maple build: read {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            collect_luau(&path, out)?;
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("luau") | Some("lua")
        ) {
            out.push(path);
        }
    }
    Ok(())
}
