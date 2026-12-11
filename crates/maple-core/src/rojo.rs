//! Resolve generated filesystem modules through the configured Rojo
//! project (O-23: `maple build` defaults to the Roblox target; the
//! require style is copied from Mint's `rojo.rs` approach — a `$path`
//! mapping table, `script`-relative requires inside one service and
//! `game:GetService` across services).
//!
//! Evidence (Round 1b M1): `docs/MINT/crates/mint-core/src/rojo.rs`
//! (`RojoMap::load`, `instance_path`, `module_require`, `access`) and
//! its unit tests `resolves_same_and_cross_root_paths` /
//! `ambiguous_mappings_fail_instead_of_guessing`; Mint's build wires it
//! through `RequireResolver` (`docs/MINT/crates/mint-core/src/build/mod.rs`)
//! which falls back to file-path `lune_require` for the Lune target —
//! Maple's `--target lune` keeps its existing file-path strings instead.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
struct Mapping {
    path: PathBuf,
    instance: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct RojoMap {
    mappings: Vec<Mapping>,
    project: PathBuf,
}

/// Normalize a path without touching the filesystem (forward slashes,
/// no `.`/`..` components) so mappings compare structurally.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

impl RojoMap {
    /// Load the `$path` mappings of a Rojo project file.
    pub fn load(project: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(project)
            .map_err(|e| format!("cannot read Rojo project {}: {e}", project.display()))?;
        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("invalid Rojo project JSON in {}: {e}", project.display()))?;
        let tree = json
            .get("tree")
            .and_then(|v| v.as_object())
            .ok_or_else(|| format!("{}: Rojo project must contain an object `tree`", project.display()))?;
        let root = project.parent().unwrap_or(Path::new("."));
        let mut mappings = Vec::new();
        fn visit(
            node: &serde_json::Map<String, serde_json::Value>,
            root: &Path,
            instance: &mut Vec<String>,
            mappings: &mut Vec<Mapping>,
        ) {
            if let Some(path) = node.get("$path").and_then(|v| v.as_str()) {
                mappings.push(Mapping {
                    path: normalize(&root.join(path)),
                    instance: instance.clone(),
                });
            }
            for (name, value) in node {
                if !name.starts_with('$')
                    && let Some(child) = value.as_object()
                {
                    instance.push(name.clone());
                    visit(child, root, instance, mappings);
                    instance.pop();
                }
            }
        }
        visit(tree, root, &mut Vec::new(), &mut mappings);
        if mappings.is_empty() {
            return Err(format!("{}: Rojo project maps no `$path` outputs", project.display()));
        }
        Ok(Self {
            mappings,
            project: project.to_owned(),
        })
    }

    /// The instance path (`[service, ..., module]`) of an output file.
    fn instance_path(&self, output: &Path) -> Result<Vec<String>, String> {
        let output = normalize(output);
        let candidates: Vec<_> = self
            .mappings
            .iter()
            .filter_map(|mapping| {
                output
                    .strip_prefix(&mapping.path)
                    .ok()
                    .map(|rel| (mapping, rel))
            })
            .collect();
        let Some(length) = candidates
            .iter()
            .map(|(mapping, _)| mapping.path.components().count())
            .max()
        else {
            return Err(format!(
                "{} is not mapped by the Rojo project {}",
                output.display(),
                self.project.display()
            ));
        };
        let nearest: Vec<_> = candidates
            .into_iter()
            .filter(|(mapping, _)| mapping.path.components().count() == length)
            .collect();
        if nearest.len() != 1 {
            return Err(format!(
                "{} has ambiguous Rojo mappings in {}",
                output.display(),
                self.project.display()
            ));
        }
        let (mapping, relative) = nearest[0];
        let mut instance = mapping.instance.clone();
        instance.extend(
            relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned()),
        );
        if mapping.path == output {
            // A project may map an individual file; its virtual node names it.
        } else if matches!(
            instance.last().map(String::as_str),
            Some("init.luau" | "init.lua")
        ) {
            // Rojo collapses `<dir>/init.luau` onto `<dir>` itself.
            instance.pop();
        } else if let Some(last) = instance.last_mut()
            && let Some(stem) = last
                .strip_suffix(".luau")
                .or_else(|| last.strip_suffix(".lua"))
        {
            *last = stem.to_owned();
        }
        if instance.len() < 2 {
            return Err(format!(
                "{}: mapped module must be under a DataModel service",
                self.project.display()
            ));
        }
        Ok(instance)
    }

    /// The require expression for `to` seen from `from`, both output
    /// files of the build. Same service: `script`-relative. Cross
    /// service: `game:GetService`. `wait` wraps each hop after the
    /// service in `:WaitForChild(...)` (client bootstrap racing
    /// ReplicatedStorage content, Mint's `client_wait_for_child`).
    pub fn module_require(&self, from: &Path, to: &Path, wait: bool) -> Result<String, String> {
        let from = self.instance_path(from)?;
        let to = self.instance_path(to)?;
        let mut expr = if from[0] == to[0] && !wait {
            if to.len() > from.len() && to.starts_with(&from) {
                let mut s = "script".to_owned();
                for part in &to[from.len()..] {
                    access(&mut s, part);
                }
                s
            } else if from == to {
                "script".to_owned()
            } else {
                let dir = &from[..from.len() - 1];
                let common = dir.iter().zip(&to).take_while(|(a, b)| a == b).count();
                let mut s = "script.Parent".to_owned();
                for _ in common..dir.len() {
                    s.push_str(".Parent");
                }
                for part in &to[common..] {
                    access(&mut s, part);
                }
                s
            }
        } else {
            let mut s = format!("game:GetService({})", serde_json::to_string(&to[0]).unwrap());
            for part in &to[1..] {
                if wait {
                    s.push_str(&format!(
                        ":WaitForChild({})",
                        serde_json::to_string(part).unwrap()
                    ));
                } else {
                    access(&mut s, part);
                }
            }
            s
        };
        if wait {
            expr.push_str(" :: ModuleScript");
        }
        Ok(format!("require({expr})"))
    }
}

/// `.name` when `part` is a Luau identifier that is not a keyword,
/// `["name"]` otherwise (Mint's `access`, same keyword list).
fn access(expr: &mut String, part: &str) {
    const KEYWORDS: [&str; 21] = [
        "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
        "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
    ];
    let ident = !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !part.starts_with(|c: char| c.is_ascii_digit())
        && !KEYWORDS.contains(&part);
    if ident {
        expr.push('.');
        expr.push_str(part);
    } else {
        expr.push_str(&format!("[{}]", serde_json::to_string(part).unwrap()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example's own mapping shape (examples/first-game).
    fn map() -> RojoMap {
        RojoMap {
            project: "/p/default.project.json".into(),
            mappings: vec![
                Mapping {
                    path: "/p/out/maple".into(),
                    instance: vec!["ReplicatedStorage".into(), "Maple".into()],
                },
                Mapping {
                    path: "/p/out/vendor".into(),
                    instance: vec!["ReplicatedStorage".into(), "Vendor".into()],
                },
            ],
        }
    }

    #[test]
    fn resolves_same_and_cross_root_paths() {
        let m = map();
        // gen.luau -> registry.luau (siblings under ReplicatedStorage.Maple).
        assert_eq!(
            m.module_require(
                Path::new("/p/out/maple/gen.luau"),
                Path::new("/p/out/maple/registry.luau"),
                false
            )
            .unwrap(),
            "require(script.Parent.registry)"
        );
        // gen.luau -> runtime/scheduler.luau (child of the Maple folder).
        assert_eq!(
            m.module_require(
                Path::new("/p/out/maple/gen.luau"),
                Path::new("/p/out/maple/runtime/scheduler.luau"),
                false
            )
            .unwrap(),
            "require(script.Parent.runtime.scheduler)"
        );
        // runtime/binding.luau -> vendor/jecs/src/jecs.luau (cross root).
        assert_eq!(
            m.module_require(
                Path::new("/p/out/maple/runtime/binding.luau"),
                Path::new("/p/out/vendor/jecs/src/jecs.luau"),
                false
            )
            .unwrap(),
            "require(script.Parent.Parent.Parent.Vendor.jecs.src.jecs)"
        );
        // init.luau collapses onto its directory node.
        assert_eq!(
            m.module_require(
                Path::new("/p/out/maple/gen.luau"),
                Path::new("/p/out/vendor/signalplus/source/init.luau"),
                false
            )
            .unwrap(),
            "require(script.Parent.Parent.Vendor.signalplus.source)"
        );
        // Unmapped output is an error, never a guess.
        assert!(m
            .module_require(
                Path::new("/p/out/maple/gen.luau"),
                Path::new("/p/unmapped/B.luau"),
                false
            )
            .is_err());
    }

    #[test]
    fn wait_mode_and_service_hop() {
        let m = map();
        // Cross-service (or wait) form goes through game:GetService.
        let mut cross = map();
        cross.mappings.push(Mapping {
            path: "/p/out/server".into(),
            instance: vec!["ServerScriptService".into(), "Server".into()],
        });
        assert_eq!(
            cross
                .module_require(
                    Path::new("/p/out/server/boot.luau"),
                    Path::new("/p/out/maple/gen.luau"),
                    false
                )
                .unwrap(),
            "require(game:GetService(\"ReplicatedStorage\").Maple.gen)"
        );
        assert_eq!(
            m.module_require(
                Path::new("/p/out/maple/boot-client.luau"),
                Path::new("/p/out/maple/gen.luau"),
                true
            )
            .unwrap(),
            "require(game:GetService(\"ReplicatedStorage\"):WaitForChild(\"Maple\"):WaitForChild(\"gen\") :: ModuleScript)"
        );
    }

    #[test]
    fn ambiguous_mappings_fail_instead_of_guessing() {
        let mut m = map();
        m.mappings.push(Mapping {
            path: "/p/out/maple".into(),
            instance: vec!["ReplicatedStorage".into(), "Other".into()],
        });
        let err = m
            .module_require(
                Path::new("/p/out/maple/gen.luau"),
                Path::new("/p/out/maple/registry.luau"),
                false
            )
            .unwrap_err();
        assert!(err.contains("ambiguous"), "{err}");
    }

    #[test]
    fn bracket_access_for_non_identifiers() {
        let mut expr = String::from("script");
        access(&mut expr, "boot-client");
        assert_eq!(expr, "script[\"boot-client\"]");
        let mut expr = String::from("script");
        access(&mut expr, "gen");
        assert_eq!(expr, "script.gen");
        let mut expr = String::from("script");
        access(&mut expr, "end");
        assert_eq!(expr, "script[\"end\"]");
    }
}
