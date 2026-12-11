//! Line-preserving Luau emitter (R1-M4; O-12, CODEGEN_NOTES.md, D040).
//!
//! The emitter works on whole input lines: the output starts as the source
//! text and statements that need rewriting overwrite their own line
//! (`out = source`, Mint's edit model). A rewrite may spill onto following
//! free lines (structure/comment/blank — unchecked by `checkLines`), never
//! onto a checked body line; when it cannot fit it is `;`-joined onto its
//! anchor line. Prelude groups pack top-down into the free lines above the
//! first block; with zero free lines they merge onto the first block's open
//! line (D040). Lines past the source's line count are generated-only.
use crate::ast::{self, BodyItem, BodyItemKind, DeclKind, Expr, FileBody, HookHead, Item, Phase, ScheduleStmt, Spanned, Stmt, Term, TermPrefix};
use crate::diagnostics::{Diagnostic, Diagnostics, Span};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Build target (O-23): `maple build` defaults to `Roblox` (instance
/// requires through the Rojo project); `Lune` keeps the file-path
/// requires the goldens, the gate and the headless tests use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildTarget {
    Roblox,
    Lune,
}

pub struct EmitOptions {
    /// Path shown in orderKeys (`<display_path>:<line>`).
    pub display_path: String,
    /// Require prefix for `maple/runtime` modules (e.g. `../../runtime`).
    /// Used only on the `Lune` target.
    pub runtime_prefix: String,
    /// Which require style to emit (D048).
    pub target: BuildTarget,
    /// Roblox target: the Rojo project that maps the build output into
    /// the DataModel (loaded by the CLI; `None` on the Lune target).
    pub rojo: Option<crate::rojo::RojoMap>,
    /// Roblox target: the build output root, the base for `from`/`to`
    /// paths handed to `RojoMap::module_require`.
    pub out_dir: Option<std::path::PathBuf>,
    /// Roblox-target require failures found during emission. Emission
    /// never fails on them (some emitters return bare strings); callers
    /// MUST check `take_errors()` after emitting and abort the build.
    pub errors: std::cell::RefCell<Vec<String>>,
}

impl Default for EmitOptions {
    fn default() -> Self {
        // Struct-level default is the self-contained Lune style: usable
        // without a Rojo project (tests, goldens). The CLI's `maple build`
        // default is `Roblox` per O-23 — set explicitly there.
        Self {
            display_path: "input.mple".into(),
            runtime_prefix: "../../runtime".into(),
            target: BuildTarget::Lune,
            rojo: None,
            out_dir: None,
            errors: std::cell::RefCell::new(Vec::new()),
        }
    }
}

impl EmitOptions {
    /// The require expression for module `to_rel` (path under the build
    /// output root) seen from `from_rel`: instance requires on the
    /// Roblox target (Mint's `module_require` style, D048), or the
    /// caller's file-path `lune_expr` unchanged on the Lune target.
    ///
    /// On the Roblox target a missing `out_dir`/`rojo` or an unmapped
    /// pair records an error in `self.errors` and returns a placeholder;
    /// callers check `take_errors()` before writing anything out.
    pub fn require(&self, from_rel: &str, to_rel: &str, lune_expr: &str) -> String {
        match self.target {
            BuildTarget::Lune => lune_expr.to_string(),
            BuildTarget::Roblox => {
                let resolved = (|| -> Result<String, String> {
                    let out = self
                        .out_dir
                        .as_ref()
                        .ok_or("roblox target: EmitOptions.out_dir not set")?;
                    let rojo = self
                        .rojo
                        .as_ref()
                        .ok_or("roblox target: no Rojo project loaded (default.project.json next to the input, or pass --target lune)")?;
                    rojo.module_require(&out.join(from_rel), &out.join(to_rel), false)
                })();
                match resolved {
                    Ok(expr) => expr,
                    Err(err) => {
                        self.errors.borrow_mut().push(err);
                        format!("require(\"<unmapped:{to_rel}>\")")
                    }
                }
            }
        }
    }

    /// Drain the require errors recorded during emission (see above).
    pub fn take_errors(&self) -> Vec<String> {
        self.errors.borrow_mut().drain(..).collect()
    }
}

pub struct EmitResult {
    pub output: String,
    /// Whole-line rewrites: (output line, source line), 1-based.
    pub remap: Vec<(usize, usize)>,
    /// Output lines past the source's line count.
    pub generated: usize,
}

/// Luau keywords (the harness's list — `checkLines` ignores them).
const KEYWORDS: &[&str] = &[
    "if", "then", "else", "elseif", "end", "do", "for", "while", "until", "repeat",
    "function", "local", "return", "and", "or", "not", "true", "false", "nil",
];

/// Globals that are never `opts.X` locals.
const BUILTINS: &[&str] = &[
    "world", "opts", "runService", "game", "script", "self", "workspace", "print", "warn",
    "error", "assert", "type", "typeof", "tostring", "tonumber", "select", "unpack", "ipairs",
    "pairs", "next", "pcall", "xpcall", "require", "coroutine", "table", "math", "string",
    "os", "task", "tick", "time", "elapsedTime", "wait", "spawn", "delay", "Instance",
    "Vector3", "Vector2", "CFrame", "Color3", "UDim", "UDim2", "Enum", "TweenInfo", "Random",
    "BrickColor", "NumberRange", "NumberSequence", "ColorSequence", "Ray", "Region3",
    "Rect", "PhysicalProperties", "Faces", "Axes", "Font", "DateTime", "utf8", "bit32",
    "buffer", "debug", "shared", "plugin", "_G", "_VERSION", "unpack",
];

fn is_keyword(word: &str) -> bool { KEYWORDS.contains(&word) }
fn is_builtin(word: &str) -> bool { BUILTINS.contains(&word) }

/// Identifiers of a line, keywords excluded (mirrors the harness).
fn identifiers(line: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    let mut current = String::new();
    for ch in line.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            current.push(ch);
        } else {
            if current.len() >= 1 && !is_keyword(&current) {
                ids.insert(current.clone());
            }
            current.clear();
        }
    }
    if !current.is_empty() && !is_keyword(&current) {
        ids.insert(current);
    }
    ids
}

/// The root prefix for a given runtime prefix: jecs sits at `<root>/vendor`
/// while the runtime sits at `<root>/.../runtime`, so `../../runtime` ->
/// `../../..` and `./runtime` -> `..` (callers append `/vendor/jecs/...`;
/// D041/D042 layouts).
fn jecs_prefix(runtime_prefix: &str) -> String {
    match runtime_prefix.rsplit_once('/') {
        Some((dir, _)) if dir == "." => "..".to_string(),
        Some((dir, _)) => format!("{dir}/.."),
        None => "..".to_string(),
    }
}

/// Render a parsed type for emitted signatures (events' field types).
fn type_text(ty: &ast::Type) -> String {
    match ty {
        ast::Type::Named { path, .. } => path
            .iter()
            .map(|p| p.value.clone())
            .collect::<Vec<_>>()
            .join("."),
        ast::Type::Table { fields, array, .. } => {
            if *array {
                let inner = fields
                    .first()
                    .map(|f| f.ty.as_ref().map(type_text).unwrap_or_else(|| "any".into()))
                    .unwrap_or_else(|| "any".into());
                format!("{{ {inner} }}")
            } else {
                let inner: Vec<String> = fields
                    .iter()
                    .map(|f| {
                        let ty = f.ty.as_ref().map(type_text).unwrap_or_else(|| "any".into());
                        format!("{}: {}", f.name.value, ty)
                    })
                    .collect();
                format!("{{ {} }}", inner.join(", "))
            }
        }
    }
}

fn is_blank_or_comment(line: &str) -> bool {
    let t = line.trim_start();
    t.is_empty() || t.starts_with("--")
}

#[derive(Clone, Debug)]
struct Block {
    open: usize,
    close: usize,
    /// `observe` / hook opens are positionally checked; phase opens are
    /// pinned by their orderKey instead.
    hookish: bool,
    phase: Option<String>,
    startup: bool,
}

struct Features {
    // event, phases, fixed (phase name, dt source text) when the schedule
    // used the SPEC §6.2 `Phase { dt = ... }` form
    schedules: Vec<(String, Vec<String>, Option<(String, String)>)>,
    startup_phases: Vec<String>,
    events: Vec<String>,
    /// `signal Name(params)` declarations (D044), source order.
    signals: Vec<String>,
    observers: usize,
    has_binding: bool,
    /// (Roblox tag name, Maple component name) — SPEC §8.2's renamed form.
    collection_tags: Vec<(String, String)>,
    linked: Vec<(String, String)>, // (attr target, component)
    lifecycle_construct: bool,
    lifecycle_destroy: bool,
    exclusive_relations: Vec<String>,
    relations: Vec<String>,
    side_client: bool,
    needs_scheduler: bool,
    needs_eventstore: bool,
    needs_observer: bool,
    needs_binding: bool,
    needs_jecs: bool,
    readers: Vec<(String, usize)>, // (event, for-line)
    /// Phases with `on <Phase>` handlers, first-use order (for the
    /// implicit `Heartbeat` declareEvent — expected17/18/19).
    on_phases: Vec<String>,
}

/// Emit a single parsed file (its own `FileBody::Schedule` supplies the
/// schedule statements). Multi-file documents go through [`emit_project`].
pub fn emit(file: &ast::File, source: &str, opts: &EmitOptions) -> Result<EmitResult, Diagnostics> {
    let schedule: Vec<ScheduleStmt> = match &file.body {
        FileBody::Schedule(stmts) => stmts.clone(),
        _ => Vec::new(),
    };
    let worlds: Vec<ast::WorldDecl> = match &file.body {
        FileBody::World(w) => w.clone(),
        _ => Vec::new(),
    };
    emit_parts(file, &schedule, &worlds, source, opts)
}

/// The generated registry module (golden 13 shape, SPEC §2.1, Q8): worlds
/// first in source order with the default marked, then declarations as ids
/// in source order across files. A separate file — no line-correspondence
/// obligation (SPEC §1.4 rule 4).
pub fn emit_registry_module(tree: &ProjectTree, opts: &EmitOptions) -> String {
    let mut out = String::new();
    out.push_str("--!strict\n");
    out.push_str(&format!(
        "-- generated by maple from {} (registry, SPEC §2.1, Q8)\n",
        opts.display_path
    ));
    let lune_jecs = format!(
        "require(\"{}/vendor/jecs/src/jecs\")",
        jecs_prefix(&opts.runtime_prefix)
    );
    out.push_str(&format!(
        "local jecs = {}\n\n",
        opts.require("maple/registry.luau", "vendor/jecs/src/jecs.luau", &lune_jecs)
    ));
    out.push_str("local Registry = {}\n\n");
    out.push_str("function Registry.register()\n");
    // Worlds, source order; default marked (D039 file kinds).
    out.push_str("\t-- @world file: worlds first (source order), default marked\n");
    out.push_str("\tlocal worlds: { [string]: any } = {\n");
    let mut default_world: Option<String> = None;
    for w in &tree.worlds {
        out.push_str(&format!(
            "\t\t{} = jecs.world(),\n",
            w.name
        ));
        if w.default && default_world.is_none() {
            default_world = Some(w.name.clone());
        }
    }
    if tree.worlds.is_empty() {
        // No `@world` file: the boot creates the default world itself.
        default_world = None;
    } else if default_world.is_none() {
        default_world = tree.worlds.first().map(|w| w.name.clone());
    }
    out.push_str("\t}\n");
    // Declaration ids, source order, on the default world (Round 1: only
    // default worlds exist — MAPLE0509 covers `in <World>`).
    let holder = default_world
        .clone()
        .unwrap_or_else(|| "worlds".to_string());
    let mut seen: Vec<String> = Vec::new();
    for item in file_items_of(tree) {
        if let Item::Decl(d) = item {
            let name = match &d.kind {
                DeclKind::Component { name, .. }
                | DeclKind::Tag { name }
                | DeclKind::Relation { name, .. }
                | DeclKind::Resource { name, .. }
                | DeclKind::Event { name, .. }
                | DeclKind::Signal { name, .. } => name.value.clone(),
                _ => continue,
            };
            if seen.contains(&name) {
                continue;
            }
            seen.push(name.clone());
            if tree.worlds.is_empty() {
                out.push_str(&format!(
                    "\tlocal {name} = jecs.component()\n",
                ));
            } else {
                out.push_str(&format!(
                    "\tlocal {name} = worlds.{holder}:component()\n",
                ));
            }
        }
    }
    out.push_str("\treturn ({\n");
    out.push_str("\t\tworlds = worlds,\n");
    if let Some(d) = &default_world {
        out.push_str(&format!("\t\tdefaultWorld = \"{d}\",\n"));
    }
    for name in &seen {
        out.push_str(&format!("\t\t{name} = {name},\n"));
    }
    out.push_str("\t} :: any)\n");
    out.push_str("end\n\n");
    out.push_str("return Registry\n");
    out
}

fn file_items_of(tree: &ProjectTree) -> &[Item] {
    // Declaration order across the project mirrors `tree.code` (document
    // order, units concatenated by parse_project).
    &tree.code
}

/// Per-side entry points (D042): the boot module wires registry + Gen +
/// RunService and hands the bundle back. Emitted only for the sides the
/// project can run on (a `@client` file gets no server boot).
pub fn emit_boot_modules(tree: &ProjectTree, opts: &EmitOptions) -> Vec<(String, String)> {
    let mut modules = Vec::new();
    let sides = match &tree.side {
        Some(ast::SideMarker { side: ast::Side::Server, .. }) => vec![ast::Side::Server],
        Some(ast::SideMarker { side: ast::Side::Client, .. }) => vec![ast::Side::Client],
        // No marker (or `@shared`) — the project runs on both sides.
        _ => vec![ast::Side::Server, ast::Side::Client],
    };
    for side in sides {
        let name = match side {
            ast::Side::Server => "boot-server",
            ast::Side::Client => "boot-client",
            // The sides list never yields Shared; keep the match total.
            ast::Side::Shared => "boot-shared",
        };
        let mut body = String::new();
        body.push_str("--!strict\n");
        body.push_str(&format!(
            "-- generated by maple: {} entry point (from {})\n",
            match side { ast::Side::Client => "client", _ => "server" },
            opts.display_path
        ));
        // Require sites: instance requires on the Roblox target (D048),
        // the existing file-path strings on the Lune target.
        let from = format!("maple/{name}");
        let lune_jecs = format!(
            "require(\"{}/vendor/jecs/src/jecs\")",
            jecs_prefix(&opts.runtime_prefix)
        );
        body.push_str(&format!(
            "local jecs = {}\n",
            opts.require(&from, "vendor/jecs/src/jecs.luau", &lune_jecs)
        ));
        body.push_str(&format!(
            "local Registry = {}\n",
            opts.require(&from, "maple/registry.luau", "require(\"./registry\")")
        ));
        body.push_str(&format!(
            "local Gen = {}\n\n",
            opts.require(&from, "maple/gen.luau", "require(\"./gen\")")
        ));
        body.push_str("local reg = Registry.register()\n");
        body.push_str(
            "local world = if reg.defaultWorld then reg.worlds[reg.defaultWorld] else jecs.world()\n",
        );
        body.push_str("local runService = game:GetService(\"RunService\")\n");
        // Build opts: side + collectionService (D050: @collection binding
        // needs the service at Gen.build time — bindTag errors without it,
        // O-18) plus every registry export (components/worlds): the
        // generated locals read `opts.<name>`, so the tag components
        // reach `Binding:bindTag`.
        body.push_str(&format!(
            "local opts = {{ side = \"{}\", collectionService = game:GetService(\"CollectionService\") }}\n",
            match side { ast::Side::Client => "client", _ => "server" }
        ));
        body.push_str("for key, value in reg do\n\topts[key] = value\nend\n");
        body.push_str("return Gen.build(world, runService, opts)\n");
        modules.push((format!("{name}.luau"), body));
    }
    modules
}

/// Emit one module from a whole project tree (document coordinates).
pub fn emit_project(
    tree: &ProjectTree,
    source: &str,
    opts: &EmitOptions,
) -> Result<EmitResult, Diagnostics> {
    let file = ast::File { side: tree.side.clone(), body: FileBody::Code(tree.code.clone()) };
    emit_parts(&file, &tree.schedule, &tree.worlds, source, opts)
}

fn emit_parts(
    file: &ast::File,
    schedule: &[ScheduleStmt],
    worlds: &[ast::WorldDecl],
    source: &str,
    opts: &EmitOptions,
) -> Result<EmitResult, Diagnostics> {
    let src_lines: Vec<&str> = source.split('\n').collect();
    let n = src_lines.len();
    let mut out: Vec<String> = src_lines.iter().map(|s| (*s).to_string()).collect();
    // Maple-only constructs (declarations, schedule statements, markers) are
    // not Luau: their lines start blank and are refilled by prelude groups
    // where they sit above the first block (O-12 rule 2: hoisted
    // declarations leave a pad).
    for (start, end) in maple_only_lines(file, schedule, worlds, source) {
        for line in start..=end.min(n) {
            if line >= 1 {
                out[line - 1] = String::new();
            }
        }
    }

    let mut blocks = Vec::new();
    let mut features = Features {
        schedules: Vec::new(),
        startup_phases: Vec::new(),
        events: Vec::new(),
        signals: Vec::new(),
        observers: 0,
        has_binding: false,
        collection_tags: Vec::new(),
        linked: Vec::new(),
        lifecycle_construct: false,
        lifecycle_destroy: false,
        exclusive_relations: Vec::new(),
        relations: Vec::new(),
        side_client: false,
        needs_scheduler: false,
        needs_eventstore: false,
        needs_observer: false,
        needs_binding: false,
        needs_jecs: false,
        readers: Vec::new(),
        on_phases: Vec::new(),
    };
    scan(file, schedule, &src_lines, &mut blocks, &mut features);

    // ---- free-name collection (opts.X locals) -----------------------------
    let declared = declared_names(file);
    let mut free_names: BTreeSet<String> = BTreeSet::new();
    collect_free_names(file, &declared, &mut free_names);

    // ---- line classification --------------------------------------------
    let mut checked = vec![false; n + 1];
    let mut reserved = vec![false; n + 1];
    for b in &blocks {
        if b.hookish {
            checked[b.open] = true;
        } else {
            reserved[b.open] = true;
        }
        for line in (b.open + 1)..=b.close.min(n) {
            if line <= n && !is_blank_or_comment(&src_lines[line - 1])
                && !identifiers(&src_lines[line - 1]).is_empty()
            {
                checked[line] = true;
            }
        }
        // Note: `identifiers` on a comment would be non-empty, but
        // checkLines skips comments (harness `isBlankOrComment`) — the
        // `!is_blank_or_comment` guard above already excludes them.
        if b.close <= n {
            reserved[b.close] = true;
        }
    }

    let first_block = blocks.first().map(|b| b.open).unwrap_or(n + 1);

    // ---- prelude ----------------------------------------------------------
    let registry = registry_names(file);
    let groups = prelude_groups(&features, &free_names, &registry, opts, &src_lines);
    let mut cursor = 1usize;
    let mut group_index = 0usize;
    while group_index < groups.len() && cursor < first_block {
        // Pack into comments / blanks / cleared Maple-only lines only —
        // never over real source code (D040: when they run out, the rest
        // merges onto the first block's open line).
        let src_line = src_lines.get(cursor - 1).copied().unwrap_or("");
        let generated_ok = out
            .get(cursor - 1)
            .map(|s| s.trim().is_empty())
            .unwrap_or(true);
        if !generated_ok && !is_blank_or_comment(src_line) {
            break;
        }
        write_line(&mut out, cursor, &groups[group_index]);
        group_index += 1;
        cursor += 1;
    }
    let mut prefix = String::new();
    let mut prelude_leftover: Vec<String> = Vec::new();
    if group_index < groups.len() {
        let rest = groups[group_index..].join("; ");
        if first_block <= n {
            // Zero (or ran-out) free lines: merge onto the first block's
            // open line (D040). `--!strict` cannot `;`-share a line, so it
            // is dropped only when it would be part of this merge.
            prefix = rest.trim_start_matches("--!strict; ").to_string();
        } else {
            // No blocks at all (a decl-only project): the remaining
            // groups become generated lines before the postlude instead
            // of being dropped — otherwise `Gen.build` never opens and
            // the output ends with a stray `end`.
            prelude_leftover = groups[group_index..].to_vec();
        }
    }

    // ---- block emission ---------------------------------------------------
    let mut emitter = Emitter {
        opts,
        src: src_lines.clone(),
        out: &mut out,
        checked: &checked,
        reserved: &reserved,
        features: &mut features,
        free_names,
        declared,
        top_items: file_items(file),
        block: 0,
        scope: Scope::root(),
        prefix_taken: false,
        obs_counter: 0,
        site_counter: 0,
    };
    for (index, block) in blocks.clone().iter().enumerate() {
        emitter.block = index;
        emitter.emit_block(block, if index == 0 { Some(prefix.as_str()) } else { None })?;
    }

    // ---- postlude ---------------------------------------------------------
    let last_line = blocks.last().map(|b| b.close).unwrap_or(first_block.min(n));
    // Emit helpers for declared events (expected11's Gen.emitDamage):
    // `event E { a: T }` -> `function Gen.emitE(a: T) events:post("E", { a = a }) end`.
    // They close over the build-local `events`, so they must be emitted
    // INSIDE the build function, before its `return`.
    let mut emit_helpers: Vec<String> = Vec::new();
    if features.needs_eventstore && !features.events.is_empty() {
        for decl in file_items(file) {
            if let Item::Decl(d) = decl {
                if let DeclKind::Event { name, fields, .. } = &d.kind {
                    let typed: Vec<(String, String)> = fields
                        .iter()
                        .filter_map(|f| match &f.kind {
                            BodyItemKind::TypedField { name, ty } => {
                                Some((name.value.clone(), type_text(ty)))
                            }
                            _ => None,
                        })
                        .collect();
                    let params: Vec<String> = typed
                        .iter()
                        .map(|(n, ty)| format!("{n}: {ty}"))
                        .collect();
                    let entries: Vec<String> =
                        typed.iter().map(|(n, _)| format!("{n} = {n}")).collect();
                    emit_helpers.push(String::new());
                    emit_helpers.push(format!(
                        "function Gen.emit{}({})",
                        name.value,
                        params.join(", ")
                    ));
                    emit_helpers.push(format!(
                        "	events:post(\"{}\", {{ {} }})",
                        name.value,
                        entries.join(", ")
                    ));
                    emit_helpers.push("end".to_string());
                }
            }
        }
    }

    let mut post = Vec::new();
    if features.needs_scheduler {
        // Fixed schedules (CODEGEN_NOTES: 07-fixed) — after the handler
        // registered the event, before connect (expected07 line 25).
        for (_, _, fixed) in &features.schedules {
            if let Some((phase, dt)) = fixed {
                post.push(format!(
                    "sched:setFixed(\"{phase}\", opts.fixedStep or {dt}, opts.maxSteps or 4)"
                ));
            }
        }
        post.push("sched:connect()".to_string());
        post.extend(emit_helpers);
        let mut keys = vec!["scheduler = sched".to_string()];
        if features.needs_eventstore {
            keys.push("events = events".to_string());
        }
        if features.needs_binding {
            keys.push("binding = binding".to_string());
        }
        if features.observers > 0 {
            let list: Vec<String> = (1..=features.observers).map(|i| format!("obs{i}")).collect();
            keys.push(format!("observers = {{ {} }}", list.join(", ")));
        }
        if !features.signals.is_empty() {
            let list: Vec<String> = features
                .signals
                .iter()
                .map(|n| format!("{n} = {n}"))
                .collect();
            keys.push(format!("signals = {{ {} }}", list.join(", ")));
        }
        // Introspection surfaces the behavioural tests drive (GOLDEN_DIFF):
        // per-site event cursors and the lifecycle listener tables.
        if !features.readers.is_empty() {
            let names: Vec<String> = if features.readers.len() == 1 {
                vec!["siteCursor".to_string()]
            } else {
                (1..=features.readers.len()).map(|i| format!("siteCursor{i}")).collect()
            };
            keys.push(format!("cursors = {{ {} }}", names.join(", ")));
        }
        if features.lifecycle_construct || features.lifecycle_destroy {
            let mut entries = Vec::new();
            if features.lifecycle_construct {
                entries.push("construct = constructListeners".to_string());
            }
            if features.lifecycle_destroy {
                entries.push("destroy = destroyListeners".to_string());
            }
            keys.push(format!("lifecycle = {{ {} }}", entries.join(", ")));
        }
        post.push(format!("return {{ {} }}", keys.join(", ")));
    } else {
        post.push("return {}".to_string());
    }
    post.push("end".to_string());
    // Exclusive relations expose their term (CODEGEN_NOTES r7 +
    // test08: `Gen.exclusiveTerm() == jecs.Exclusive`).
    if !features.exclusive_relations.is_empty() {
        post.push(String::new());
        post.push("function Gen.exclusiveTerm(): any".to_string());
        post.push("	return jecs.Exclusive".to_string());
        post.push("end".to_string());
    }
    post.push(String::new());
    post.push("return Gen".to_string());
    let mut at = (last_line + 1).max(1);
    let mut overwritten_tail: Vec<String> = Vec::new();
    for text in prelude_leftover {
        write_line(&mut out, at, &text);
        at += 1;
    }
    for text in post {
        if at <= n && !src_lines[at - 1].trim().is_empty() {
            overwritten_tail.push(src_lines[at - 1].to_string());
        }
        write_line(&mut out, at, &text);
        at += 1;
    }
    // Preserve tail comments the postlude displaced (CODEGEN_NOTES golden
    // shape: verbose comments live after `return Gen`).
    for text in overwritten_tail {
        out.push(text);
    }

    // ---- assemble result --------------------------------------------------
    let mut remap = Vec::new();
    for (i, (before, after)) in src_lines.iter().zip(out.iter()).enumerate() {
        if before != after {
            remap.push((i + 1, i + 1));
        }
    }
    let generated = out.len().saturating_sub(n);
    let mut output = out.join("\n");
    if source.ends_with('\n') {
        output.push('\n');
    }
    Ok(EmitResult { output, remap, generated })
}

fn write_line(out: &mut Vec<String>, line: usize, text: &str) {
    while out.len() < line {
        out.push(String::new());
    }
    out[line - 1] = text.to_string();
}

// ---------------------------------------------------------------------------
// Scanning
// ---------------------------------------------------------------------------

/// Document lines occupied by Maple-only syntax (cleared from the output).
fn maple_only_lines(
    file: &ast::File,
    schedule: &[ScheduleStmt],
    worlds: &[ast::WorldDecl],
    source: &str,
) -> Vec<(usize, usize)> {
    let end_line = |span: &Span| -> usize {
        source[..span.end.min(source.len())].matches('\n').count() + 1
    };
    let mut lines = Vec::new();
    if let Some(side) = &file.side {
        lines.push((side.span.line, side.span.line));
    }
    for s in schedule {
        let span = match s {
            ScheduleStmt::Schedule { span, .. }
            | ScheduleStmt::Startup { span, .. }
            | ScheduleStmt::Enable { span, .. } => span,
        };
        lines.push((span.line, end_line(span)));
    }
    for w in worlds {
        lines.push((w.span.line, end_line(&w.span)));
    }
    if let FileBody::World(body_worlds) = &file.body {
        for w in body_worlds {
            lines.push((w.span.line, end_line(&w.span)));
        }
    }
    // File-level `@world` / `@schedule` attribute lines (their spans are
    // not attached to a declaration).
    for (index, text) in source.lines().enumerate() {
        let trimmed = text.trim();
        if trimmed == "@world" || trimmed == "@schedule" {
            lines.push((index + 1, index + 1));
        }
    }
    // Direct top-level iteration: `walk_items` recurses into nested items,
    // which (with the recurse_stmt walk below) would scan statements twice.
    for item in file_items(file) {
        if let Item::Decl(d) = item {
            let start = d.attributes
                .first()
                .map(|a| a.span.line)
                .unwrap_or(d.span.line)
                .min(d.span.line);
            lines.push((start, end_line(&d.span)));
        }
    }
    lines
}

/// Components/tags/relations/resources: bound as `opts.X` locals in the
/// prelude (source order), joined by any external free names.
fn registry_names(file: &ast::File) -> Vec<String> {
    let mut names = Vec::new();
    walk_items(file_items(file), &mut |item| {
        if let Item::Decl(d) = item {
            match &d.kind {
                DeclKind::Component { name, .. }
                | DeclKind::Tag { name }
                | DeclKind::Relation { name, .. }
                | DeclKind::Resource { name, .. } => names.push(name.value.clone()),
                _ => {}
            }
        }
    });
    names
}

fn declared_names(file: &ast::File) -> HashSet<String> {
    let mut names = HashSet::new();
    walk_items(file_items(file), &mut |item| {
        if let Item::Decl(d) = item {
            match &d.kind {
                DeclKind::Component { name, .. } | DeclKind::Resource { name, .. } => {
                    names.insert(name.value.clone());
                }
                DeclKind::Tag { name }
                | DeclKind::Relation { name, .. }
                | DeclKind::Event { name, .. }
                | DeclKind::Signal { name, .. } => {
                    names.insert(name.value.clone());
                }
                DeclKind::Struct { name, .. } => {
                    names.insert(name.value.clone());
                }
                DeclKind::Service { names: service_names, .. } => {
                    for s in service_names {
                        names.insert(s.value.clone());
                    }
                }
                DeclKind::Query { name, .. } => {
                    if let Some(q) = name {
                        names.insert(q.value.clone());
                    }
                }
            }
        }
    });
    names
}

fn file_items(file: &ast::File) -> &[Item] {
    match &file.body {
        FileBody::Code(items) => items,
        _ => &[],
    }
}

fn scan(file: &ast::File, schedule: &[ScheduleStmt], src: &[&str], blocks: &mut Vec<Block>, f: &mut Features) {
    {
        let stmts = schedule;
        for s in stmts {
            match s {
                ScheduleStmt::Schedule { event, phases, .. } => {
                    f.needs_scheduler = true;
                    let names: Vec<String> = phases
                        .iter()
                        .map(|p| match p {
                            Phase::Name(n) => n.value.clone(),
                            Phase::Fixed { name, .. } => name.value.clone(),
                        })
                        .collect();
                    let dt_fixed = phases.iter().find_map(|p| match p {
                        Phase::Fixed { name, dt, .. } => {
                            let full = src.join("\n");
                            Some((
                                name.value.clone(),
                                full.get(dt.span().start..dt.span().end)
                                    .unwrap_or("1 / 60")
                                    .to_string(),
                            ))
                        }
                        _ => None,
                    });
                    f.schedules.push((event.value.clone(), names, dt_fixed));
                }
                ScheduleStmt::Startup { phase, .. } => {
                    if !f.startup_phases.contains(phase) {
                        f.startup_phases.push(phase.clone());
                    }
                }
                ScheduleStmt::Enable { .. } => {}
            }
        }
    }
    f.side_client = matches!(file.side, Some(ast::SideMarker { side: ast::Side::Client, .. }));

    // Direct top-level iteration: `walk_items` recurses into nested items,
    // which (with recurse_stmt below) would scan statements twice.
    for item in file_items(file) {
        if let Item::Decl(d) = item {
            match &d.kind {
                DeclKind::Event { name, .. } => {
                    f.events.push(name.value.clone());
                    f.needs_eventstore = true;
                }
                DeclKind::Signal { name, .. } => {
                    if !f.signals.contains(&name.value) {
                        f.signals.push(name.value.clone());
                    }
                }
                DeclKind::Relation { name, .. } => {
                    f.relations.push(name.value.clone());
                    if d.attributes.iter().any(|a| a.name.value == "exclusive") {
                        f.exclusive_relations.push(name.value.clone());
                    }
                }
                DeclKind::Component { .. } | DeclKind::Tag { .. } | DeclKind::Resource { .. } => {}
                _ => {}
            }
            for a in &d.attributes {
                match a.name.value.as_str() {
                    "collection" => {
                        f.has_binding = true;
                        f.needs_binding = true;
                        // SPEC §8.2: `@collection tag X` binds Roblox tag X;
                        // `@collection("EnemyNPC") tag Enemy` binds the
                        // explicit Roblox tag to the Maple component Enemy.
                        if let DeclKind::Tag { name } = &d.kind {
                            let roblox = a
                                .args
                                .iter()
                                .find_map(|arg| match arg {
                                    // The string token keeps its quotes.
                                    ast::AttrArg::Str(s) => {
                                        Some(s.value.trim_matches('"').to_string())
                                    }
                                    _ => None,
                                })
                                .unwrap_or_else(|| name.value.clone());
                            let entry = (roblox, name.value.clone());
                            if !f.collection_tags.contains(&entry) {
                                f.collection_tags.push(entry);
                            }
                        }
                    }
                    "linked" => {
                        f.has_binding = true;
                        f.needs_binding = true;
                        if let DeclKind::Component { name, .. } = &d.kind {
                            f.linked.push((a.args.first().map(|_| "inst").unwrap_or("inst").to_string(), name.value.clone()));
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Item::Stmt(stmt) = item {
            scan_stmt(stmt, src, blocks, f);
        }
    }
}

fn scan_stmt(stmt: &Stmt, src: &[&str], blocks: &mut Vec<Block>, f: &mut Features) {
    match stmt {
        Stmt::On { head, span, .. } => {
            let open = span.line;
            let close = find_close(src, open);
            let hookish = !matches!(head, HookHead::Phase { .. });
            let (phase, startup) = match head {
                HookHead::Phase { phase, .. } => {
                    (Some(phase.value.clone()), is_startup(&phase.value))
                }
                _ => (None, false),
            };
            if let HookHead::Lifecycle { verb, .. } = head {
                if verb.value == "construct" {
                    f.lifecycle_construct = true;
                } else {
                    f.lifecycle_destroy = true;
                }
            }
            if let Some(p) = &phase {
                if !is_startup(p) && !f.on_phases.contains(p) {
                    f.on_phases.push(p.clone());
                }
            }
            blocks.push(Block { open, close, hookish, phase, startup });
            f.needs_scheduler = true;
            recurse_stmt(stmt, src, blocks, f);
        }
        Stmt::Observe { span, .. } => {
            let open = span.line;
            let close = find_close(src, open);
            f.observers += 1;
            f.needs_observer = true;
            blocks.push(Block { open, close, hookish: true, phase: None, startup: false });
            recurse_stmt(stmt, src, blocks, f);
        }
        Stmt::Emit { .. } => {
            f.needs_eventstore = true;
            recurse_stmt(stmt, src, blocks, f);
        }
        _ => recurse_stmt(stmt, src, blocks, f),
    }
}

fn is_startup(name: &str) -> bool {
    matches!(name, "PreStartup" | "Startup" | "PostStartup" | "Ready")
}

/// The column-0 `end` closing the block at `open` (the harness's rule).
fn find_close(src: &[&str], open: usize) -> usize {
    for (i, line) in src.iter().enumerate().skip(open) {
        if *line == "end" {
            return i + 1;
        }
    }
    src.len()
}

fn recurse_stmt(stmt: &Stmt, src: &[&str], blocks: &mut Vec<Block>, f: &mut Features) {
    match stmt {
        Stmt::On { body, .. } | Stmt::Observe { body, .. } => {
            for item in body {
                if let Item::Stmt(s) = item {
                    scan_stmt(s, src, blocks, f);
                }
            }
        }
        Stmt::If { arms, otherwise, .. } => {
            for (_, body) in arms {
                for item in body {
                    if let Item::Stmt(s) = item {
                        scan_stmt(s, src, blocks, f);
                    }
                }
            }
            if let Some(body) = otherwise {
                for item in body {
                    if let Item::Stmt(s) = item {
                        scan_stmt(s, src, blocks, f);
                    }
                }
            }
        }
        Stmt::While { body, .. }
        | Stmt::Repeat { body, .. }
        | Stmt::Do { body, .. }
        | Stmt::ForNum { body, .. } => {
            for item in body {
                if let Item::Stmt(s) = item {
                    scan_stmt(s, src, blocks, f);
                }
            }
        }
        Stmt::ForIn { iter, body, .. } => {
            if let ast::Iterator::Events { event, span } = iter {
                f.readers.push((event.value.clone(), span.line));
                f.needs_eventstore = true;
            }
            for item in body {
                if let Item::Stmt(s) = item {
                    scan_stmt(s, src, blocks, f);
                }
            }
        }
        Stmt::Local { value, func, .. } => {
            if let Some(Expr::Func { func: inner, .. }) = value {
                for item in &inner.body {
                    if let Item::Stmt(s) = item {
                        scan_stmt(s, src, blocks, f);
                    }
                }
            }
            if let Some(func) = func {
                for item in &func.body {
                    if let Item::Stmt(s) = item {
                        scan_stmt(s, src, blocks, f);
                    }
                }
            }
        }
        Stmt::Function { func, .. } => {
            for item in &func.body {
                if let Item::Stmt(s) = item {
                    scan_stmt(s, src, blocks, f);
                }
            }
        }
        Stmt::Expr { expr, .. } => {
            if let Expr::Func { func, .. } = expr {
                for item in &func.body {
                    if let Item::Stmt(s) = item {
                        scan_stmt(s, src, blocks, f);
                    }
                }
            }
        }
        _ => {}
    }
}

fn walk_items(items: &[Item], f: &mut dyn FnMut(&Item)) {
    for item in items {
        f(item);
        if let Item::Stmt(stmt) = item {
            walk_stmt(stmt, f);
        }
    }
}

fn walk_stmt(stmt: &Stmt, f: &mut dyn FnMut(&Item)) {
    let mut each = |items: &[Item]| walk_items(items, f);
    match stmt {
        Stmt::On { body, .. } | Stmt::Observe { body, .. } => each(body),
        Stmt::If { arms, otherwise, .. } => {
            for (_, body) in arms {
                each(body);
            }
            if let Some(body) = otherwise {
                each(body);
            }
        }
        Stmt::While { body, .. }
        | Stmt::Repeat { body, .. }
        | Stmt::Do { body, .. }
        | Stmt::ForNum { body, .. } => each(body),
        Stmt::ForIn { body, .. } => each(body),
        Stmt::Local { value, func, .. } => {
            if let Some(Expr::Func { func, .. }) = value {
                each(&func.body);
            }
            if let Some(func) = func {
                each(&func.body);
            }
        }
        Stmt::Function { func, .. } => each(&func.body),
        Stmt::Expr { expr, .. } => {
            if let Expr::Func { func, .. } = expr {
                each(&func.body);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Free names (external sinks: `local X = opts.X`)
// ---------------------------------------------------------------------------

fn collect_free_names(file: &ast::File, declared: &HashSet<String>, out: &mut BTreeSet<String>) {
    // Top level only: `collect_stmt_names` recurses with its own scopes, and
    // `walk_items` would additionally hand nested statements to a root-scope
    // pass (leaking loop variables as free names).
    let mut scope: HashSet<String> = HashSet::new();
    for item in file_items(file) {
        if let Item::Stmt(stmt) = item {
            collect_stmt_names(stmt, declared, &mut scope, out);
        }
    }
}

fn collect_stmt_names(
    stmt: &Stmt,
    declared: &HashSet<String>,
    scope: &mut HashSet<String>,
    out: &mut BTreeSet<String>,
) {
    match stmt {
        Stmt::On { params, body, head, .. } => {
            let mut inner = scope.clone();
            match head {
                HookHead::Component { component, verb, .. } => {
                    if verb.value == "change" {
                        // `on change Health(e, new)` — new is bound by codegen.
                    }
                    inner.insert(component.value.clone());
                }
                HookHead::Lifecycle { .. } | HookHead::PhaseState { .. } | HookHead::Phase { .. } => {}
            }
            for p in params {
                inner.insert(p.name.value.clone());
            }
            for item in body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                }
        }
        Stmt::Observe { params, body, .. } => {
            let mut inner = scope.clone();
            for p in params {
                inner.insert(p.name.value.clone());
            }
            for item in body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                }
        }
        Stmt::ForIn { names, body, .. } => {
            let mut inner = scope.clone();
            for n in names {
                inner.insert(n.value.clone());
            }
            for item in body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                }
        }
        Stmt::If { arms, otherwise, .. } => {
            for (_, body) in arms {
                for item in body {
                        if let Item::Stmt(s) = item {
                            collect_stmt_names(s, declared, scope, out);
                        }
                    }
            }
            if let Some(body) = otherwise {
                for item in body {
                        if let Item::Stmt(s) = item {
                            collect_stmt_names(s, declared, scope, out);
                        }
                    }
            }
        }
        Stmt::While { body, .. }
        | Stmt::Repeat { body, .. }
        | Stmt::Do { body, .. }
        | Stmt::ForNum { body, .. } => {
            for item in body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, scope, out);
                    }
                }
        }
        Stmt::Local { name, value, func, .. } => {
            if let Some(v) = value {
                collect_expr_names(v, declared, scope, out);
            }
            scope.insert(name.value.clone());
            if let Some(func) = func {
                let mut inner = scope.clone();
                for p in &func.params {
                    inner.insert(p.name.value.clone());
                }
                for item in &func.body {
                        if let Item::Stmt(s) = item {
                            collect_stmt_names(s, declared, &mut inner, out);
                        }
                    }
            }
            if let Some(Expr::Func { func, .. }) = value {
                let mut inner = scope.clone();
                for p in &func.params {
                    inner.insert(p.name.value.clone());
                }
                for item in &func.body {
                        if let Item::Stmt(s) = item {
                            collect_stmt_names(s, declared, &mut inner, out);
                        }
                    }
            }
        }
        Stmt::Function { name, func, .. } => {
            collect_expr_names(name, declared, scope, out);
            let mut inner = scope.clone();
            for p in &func.params {
                inner.insert(p.name.value.clone());
            }
            for item in &func.body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                }
        }
        Stmt::Assign { target, value, .. } => {
            collect_expr_names(value, declared, scope, out);
            collect_expr_names(target, declared, scope, out);
        }
        Stmt::Expr { expr, .. } => collect_expr_names(expr, declared, scope, out),
        Stmt::Return { values, .. } => {
            for v in values {
                collect_expr_names(v, declared, scope, out);
            }
        }
        Stmt::Entity { body, .. } => {
            for item in body {
                collect_body_names(item, declared, scope, out);
            }
        }
        Stmt::Emit { body, .. } => {
            for item in body {
                collect_body_names(item, declared, scope, out);
            }
        }
        Stmt::Enable { .. } | Stmt::Break { .. } | Stmt::Continue { .. } => {}
    }
}

fn collect_body_names(item: &BodyItem, declared: &HashSet<String>, scope: &HashSet<String>, out: &mut BTreeSet<String>) {
    match &item.kind {
        BodyItemKind::Assign { value, .. } => collect_expr_names(value, declared, scope, out),
        BodyItemKind::RelationCall { arg, .. } => {
            if let ast::RelationArg::Expr(e) = arg {
                collect_expr_names(e, declared, scope, out);
            }
        }
        BodyItemKind::RelationAssign { arg, value, .. } => {
            if let ast::RelationArg::Expr(e) = arg {
                collect_expr_names(e, declared, scope, out);
            }
            collect_expr_names(value, declared, scope, out);
        }
        BodyItemKind::Bare { .. } | BodyItemKind::TypedField { .. } => {}
    }
}

fn collect_expr_names(expr: &Expr, declared: &HashSet<String>, scope: &HashSet<String>, out: &mut BTreeSet<String>) {
    match expr {
        Expr::Lit { text, .. } => {
            if text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && text.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                && !is_keyword(text)
                && !is_builtin(text)
                && !scope.contains(text)
                && !declared.contains(text)
            {
                out.insert(text.clone());
            }
        }
        Expr::Index { base, key, .. } => {
            collect_expr_names(base, declared, scope, out);
            // `a.b` / `a:b` — the key is a field or method name, not a
            // variable; only computed keys (`a[b]`) collect.
            if !matches!(key.as_ref(), Expr::Lit { .. }) {
                collect_expr_names(key, declared, scope, out);
            }
        }
        Expr::Call { callee, args, .. } => {
            collect_expr_names(callee, declared, scope, out);
            for a in args {
                collect_expr_names(a, declared, scope, out);
            }
        }
        Expr::Binary { lhs, rhs, .. } => {
            collect_expr_names(lhs, declared, scope, out);
            collect_expr_names(rhs, declared, scope, out);
        }
        Expr::Unary { operand, .. } => collect_expr_names(operand, declared, scope, out),
        Expr::Table { entries, .. } => {
            for e in entries {
                match e {
                    ast::TableEntry::Pair { key, value } => {
                        // `name = v` keys are field names; `[expr] = v`
                        // computes its key.
                        if !matches!(key, Expr::Lit { .. }) {
                            collect_expr_names(key, declared, scope, out);
                        }
                        collect_expr_names(value, declared, scope, out);
                    }
                    ast::TableEntry::Value(v) => collect_expr_names(v, declared, scope, out),
                }
            }
        }
        Expr::Func { func, .. } => {
            let mut inner = scope.clone();
            for p in &func.params {
                inner.insert(p.name.value.clone());
            }
            for item in &func.body {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                }
        }
        Expr::Paren { inner, .. } => collect_expr_names(inner, declared, scope, out),
        Expr::Entity { body, .. } => {
            for b in body {
                collect_body_names(b, declared, scope, out);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Prelude
// ---------------------------------------------------------------------------

fn prelude_groups(
    f: &Features,
    free_names: &BTreeSet<String>,
    registry: &[String],
    opts: &EmitOptions,
    src: &[&str],
) -> Vec<String> {
    let _ = src;
    let mut groups: Vec<String> = Vec::new();
    groups.push("--!strict".to_string());
    groups.push(format!("-- generated by maple from {}", opts.display_path));
    // Require sites: instance requires on the Roblox target (D048),
    // byte-identical file-path strings on the Lune target.
    let gen_from = "maple/gen.luau";
    if f.needs_jecs || !f.exclusive_relations.is_empty() || !f.relations.is_empty() {
        let lune = format!(
            "require(\"{}/vendor/jecs/src/jecs\")",
            jecs_prefix(&opts.runtime_prefix)
        );
        groups.push(format!(
            "local jecs = {}",
            opts.require(gen_from, "vendor/jecs/src/jecs.luau", &lune)
        ));
    }
    if f.needs_scheduler {
        let lune = format!("require(\"{}/scheduler\")", opts.runtime_prefix);
        groups.push(format!(
            "local Scheduler = {}",
            opts.require(gen_from, "maple/runtime/scheduler.luau", &lune)
        ));
    }
    if f.needs_eventstore {
        let lune = format!("require(\"{}/events\")", opts.runtime_prefix);
        groups.push(format!(
            "local EventStore = {}",
            opts.require(gen_from, "maple/runtime/events.luau", &lune)
        ));
    }
    if f.needs_observer {
        let lune = format!("require(\"{}/observer\")", opts.runtime_prefix);
        groups.push(format!(
            "local Observer = {}",
            opts.require(gen_from, "maple/runtime/observer.luau", &lune)
        ));
    }
    if f.needs_binding {
        let lune = format!("require(\"{}/binding\")", opts.runtime_prefix);
        groups.push(format!(
            "local Binding = {}",
            opts.require(gen_from, "maple/runtime/binding.luau", &lune)
        ));
    }
    if !f.signals.is_empty() {
        let lune = format!("require(\"{}/Signal\")", opts.runtime_prefix);
        groups.push(format!(
            "local Signal = {}",
            opts.require(gen_from, "maple/runtime/Signal.luau", &lune)
        ));
    }
    groups.push("local Gen = {}".to_string());
    groups.push("function Gen.build(world: any, runService: any, opts: any?)".to_string());
    groups.push("opts = opts or {}".to_string());

    // Registry / external locals, source order then free names, three per
    // line (golden shape: `local Position, Velocity, Shield = opts....`).
    let mut all_locals: Vec<String> = registry.to_vec();
    for name in free_names {
        if !all_locals.contains(name) {
            all_locals.push(name.clone());
        }
    }
    for chunk in all_locals.chunks(3) {
        let names = chunk.join(", ");
        let values: Vec<String> = chunk.iter().map(|n| format!("opts.{n}")).collect();
        groups.push(format!("local {names} = {}", values.join(", ")));
    }

    // Signals (D044): one build-local instance per `signal` declaration,
    // returned in the bundle so handlers and tests share it.
    for name in &f.signals {
        groups.push(format!("local {name} = Signal.new()"));
    }

    // Events store + declarations.
    if f.needs_eventstore {
        let mut chain = "local events = EventStore.new()".to_string();
        for e in &f.events {
            chain.push_str(&format!("; events:declare(\"{e}\")"));
        }
        groups.push(chain);
    }

    // Exclusive relations mark their relation id (CODEGEN_NOTES r7): the
    // pair replaces the holder's previous target (Q6).
    for r in &f.exclusive_relations {
        groups.push(format!("world:add({r}, jecs.Exclusive)"));
    }

    // Scheduler line with home-schedule rotation (O-08) and side default.
    if f.needs_scheduler {
        // SPEC Q15: PreRender/RenderStepped are client-only — a project
        // scheduling them defaults to the client side (expected20).
        let client_only = |event: &str| matches!(event, "PreRender" | "RenderStepped");
        let side = if f.side_client
            || f.schedules.iter().any(|(event, _, _)| client_only(event))
        {
            "client"
        } else {
            "server"
        };
        let mut init = format!(
            "local sched = Scheduler.new({{ runService = runService, side = opts.side or \"{side}\""
        );
        if let Some((home, _, _)) = f.schedules.first() {
            if f.needs_eventstore {
                let cond = format!("ev == \"{home}\"");
                init.push_str(&format!(
                    ", onTickEnd = function(ev: string) if {cond} then events:rotate(\"{}\") end end",
                    f.events.first().cloned().unwrap_or_default()
                ));
            }
        }
        init.push_str(" })");
        groups.push(init);
    }

    // Implicit schedule: `on <Phase>()` with no `@schedule` statement
    // declares on the default home event (expected17/18/19: Heartbeat).
    let covered: Vec<&String> = f.schedules.iter().flat_map(|(_, phases, _)| phases).collect();
    let implicit: Vec<&String> = f
        .on_phases
        .iter()
        .filter(|p| !covered.contains(p))
        .collect();
    if !implicit.is_empty() {
        let list: Vec<String> = implicit.iter().map(|p| format!("\"{p}\"")).collect();
        groups.push(format!("sched:declareEvent(\"Heartbeat\", {{ {} }})", list.join(", ")));
    }

    // declareEvent per schedule statement (listed order = phase order, O-05).
    for (index, (event, phases, _)) in f.schedules.iter().enumerate() {
        let phases_list: Vec<String> = phases.iter().map(|p| format!("\"{p}\"")).collect();
        let text = format!("sched:declareEvent(\"{event}\", {{ {} }})", phases_list.join(", "));
        if index == 0 {
            groups.push(text);
        } else if let Some(last) = groups.last_mut() {
            last.push_str(&format!("; {text}"));
        }
    }

    // Startup file lists (B3 note: compile down to declareStartup).
    if !f.startup_phases.is_empty() {
        let list: Vec<String> = f.startup_phases.iter().map(|p| format!("\"{p}\"")).collect();
        groups.push(format!("sched:declareStartup({{ {} }})", list.join(", ")));
    }

    // Event reader cursors (one per `for ev in events` site).
    for (index, (event, line)) in f.readers.iter().enumerate() {
        let name = if f.readers.len() == 1 {
            "siteCursor".to_string()
        } else {
            format!("siteCursor{}", index + 1)
        };
        groups.push(format!(
            "local {name} = events:reader(\"{event}\", \"{}:{line}\")",
            opts.display_path
        ));
    }

    // Lifecycle listener tables (D022 scope). The element type is
    // annotated (R1b-M3): without it the new solver unifies the table
    // with the `fn(entity)` loop's `...unknown` return pack and the
    // `table.insert` callback fails (`luau-lsp --flag:LuauSolverV2=true`).
    if f.lifecycle_construct || f.lifecycle_destroy {
        groups.push(
            "local constructListeners: { (any) -> () }, destroyListeners: { (any) -> () } = {}, {}"
                .to_string(),
        );
    }

    // Collection/linked binding bootstrap.
    if f.needs_binding && !f.collection_tags.is_empty() {
        let tags: Vec<String> = f
            .collection_tags
            .iter()
            .map(|(roblox, maple)| format!("binding:bindTag(\"{roblox}\", opts.{maple})"))
            .collect();
        groups.push(format!(
            "local binding = Binding.new(world, opts.collectionService, {{}}); {}",
            tags.join("; ")
        ));
    } else if f.needs_binding {
        groups.push("local binding = Binding.new(world, opts.collectionService, {})".to_string());
    }
    groups
}

// ---------------------------------------------------------------------------
// Statement emission
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Scope {
    /// Query-bound names -> component.
    bindings: HashMap<String, String>,
    /// Entity-valued locals (from `entity {}` / queries) for method rewrites.
    entities: HashSet<String>,
    /// The current query loop's entity variable (for `set` rewrites).
    loop_entity: Option<String>,
    /// Loop variable -> component (for `op=` rewrites).
    loop_components: HashMap<String, String>,
    /// Declared locals in scope.
    locals: HashSet<String>,
}

impl Scope {
    fn root() -> Self {
        Self {
            bindings: HashMap::new(),
            entities: HashSet::new(),
            loop_entity: None,
            loop_components: HashMap::new(),
            locals: HashSet::new(),
        }
    }
}

struct Emitter<'a> {
    opts: &'a EmitOptions,
    src: Vec<&'a str>,
    out: &'a mut Vec<String>,
    checked: &'a [bool],
    reserved: &'a [bool],
    features: &'a mut Features,
    free_names: BTreeSet<String>,
    declared: HashSet<String>,
    top_items: &'a [Item],
    block: usize,
    scope: Scope,
    prefix_taken: bool,
    obs_counter: usize,
    site_counter: usize,
}

impl<'a> Emitter<'a> {
    /// The 1-based line of a span's end offset.
    fn end_line(&self, span: &Span) -> usize {
        let joined = self.src.join("\n");
        joined[..span.end.min(joined.len())].matches('\n').count() + 1
    }

    fn line_text(&self, line: usize) -> String {
        self.src.get(line - 1).map(|s| (*s).to_string()).unwrap_or_default()
    }

    /// Write `content` at `line`; `extra` lines spill onto following free
    /// lines. Returns Err(MAPLE0103) when a continuation would land on a
    /// checked line (D040's invariant).
    fn write(&mut self, line: usize, content: &str, extra: &[String]) -> Result<(), Diagnostics> {
        self.write_joined(line, content, extra, "; ")
    }

    /// Write `content` at `line` and `extra` on the following lines when
    /// they are all free; otherwise `;`-join everything onto `line` (D040's
    /// fallback — decided before any write, never partially).
    fn write_joined(
        &mut self,
        line: usize,
        content: &str,
        extra: &[String],
        joiner: &str,
    ) -> Result<(), Diagnostics> {
        if line == 0 || line > self.src.len() + 1 {
            return Err(Diagnostic::error(
                "MAPLE0103",
                Path::new(&self.opts.display_path),
                "",
                Span { start: 0, end: 0, line: line.max(1), column: 1 },
                "compiler edit changed the source line count (report this compiler bug)",
                "the emitter's line model cannot place this expansion without shifting lines (D040)",
            )
            .into());
        }
        let fits = extra.iter().enumerate().all(|(i, _)| {
            let at = line + 1 + i;
            at < self.checked.len() && !self.checked[at] && !self.reserved[at]
        });
        if fits {
            write_line(self.out, line, content);
            for (i, text) in extra.iter().enumerate() {
                write_line(self.out, line + 1 + i, text);
            }
        } else {
            let joined = std::iter::once(content.to_string())
                .chain(extra.iter().cloned())
                .collect::<Vec<_>>()
                .join(joiner);
            write_line(self.out, line, &joined);
        }
        Ok(())
    }

    fn emit_block(&mut self, block: &Block, prefix: Option<&str>) -> Result<(), Diagnostics> {
        let line = block.open;
        let source_line = self.line_text(line);
        let mut content = prefix.filter(|p| !p.is_empty()).map(|p| p.to_string());

        match self.classify_block(block, &source_line) {
            BlockKind::Phase { phase, startup } => {
                let key = format!("{}:{}", self.opts.display_path, line);
                let text = if startup {
                    format!("sched:registerStartup(\"{phase}\", \"{key}\", function()")
                } else {
                    format!("sched:register(\"{phase}\", \"{key}\", function()")
                };
                let full = match &mut content {
                    Some(p) => {
                        p.push_str(&format!("; {text}"));
                        p.clone()
                    }
                    None => text,
                };
                self.write(line, &full, &[])?;
                if let Some(stmt) = self.block_stmt(block).cloned() {
                    self.emit_body_at(&stmt, block)?;
                }
                let close = "end)";
                self.write(block.close, close, &[])?;
            }
            BlockKind::HookAdd { component } => {
                let params = self.block_params(block);
                let sig = hook_signature(&params, 3);
                let text = format!("world:added({component}, function({sig})");
                let full = self.join_prefix(content, text);
                self.write(line, &full, &[])?;
                self.emit_body_simple(block)?;
                self.write(block.close, "end)", &[])?;
            }
            BlockKind::HookRemove { component } => {
                let params = self.block_params(block);
                let sig = if params.is_empty() { "e".to_string() } else { params[0].clone() };
                let text = format!("world:removed({component}, function({sig}: any)");
                let full = self.join_prefix(content, text);
                self.write(line, &full, &[])?;
                self.emit_body_simple(block)?;
                self.write(block.close, "end)", &[])?;
            }
            BlockKind::HookChange { component } => {
                let params = self.block_params(block);
                let sig = hook_signature(&params, 3);
                let text = format!("world:changed({component}, function({sig})");
                let full = self.join_prefix(content, text);
                self.write(line, &full, &[])?;
                self.emit_body_simple(block)?;
                self.write(block.close, "end)", &[])?;
            }
            BlockKind::Lifecycle { verb } => {
                let params = self.block_params(block);
                let sig = if params.is_empty() { "e".to_string() } else { format!("{}: any", params[0]) };
                let table = if verb == "construct" { "constructListeners" } else { "destroyListeners" };
                let text = format!("table.insert({table}, function({sig})");
                let full = self.join_prefix(content, text);
                self.write(line, &full, &[])?;
                self.emit_body_simple(block)?;
                self.write(block.close, "end)", &[])?;
            }
            BlockKind::PhaseState { enable, phase } => {
                let verb = if enable { "true" } else { "false" };
                let text = format!("sched:setEnabled(\"{phase}\", {verb})");
                let full = self.join_prefix(content, text);
                self.write(line, &full, &[])?;
                self.write(block.close, "", &[])?;
            }
            BlockKind::Observe => {
                self.emit_observe(block, content.take())?;
            }
        }
        Ok(())
    }

    fn join_prefix(&self, content: Option<String>, text: String) -> String {
        match content {
            Some(mut p) => {
                p.push_str(&format!("; {text}"));
                p
            }
            None => text,
        }
    }

    fn classify_block(&self, block: &Block, _source_line: &str) -> BlockKind {
        if let Some(phase) = &block.phase {
            return BlockKind::Phase { phase: phase.clone(), startup: block.startup };
        }
        // The head is on the open line: re-read it.
        let line = self.line_text(block.open);
        if line.trim_start().starts_with("observe ") {
            return BlockKind::Observe;
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("on ") {
            let mut words = rest.split_whitespace();
            let first = words.next().unwrap_or("");
            match first {
                "add" | "change" | "remove" => {
                    // The head is source text: `Health(e, new)` keeps the
                    // params attached to the name token.
                    let component = words
                        .next()
                        .unwrap_or("")
                        .split('(')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    return match first {
                        "add" => BlockKind::HookAdd { component },
                        "remove" => BlockKind::HookRemove { component },
                        _ => BlockKind::HookChange { component },
                    };
                }
                "construct" | "destroy" => {
                    return BlockKind::Lifecycle { verb: first.to_string() }
                }
                "enable" | "disable" => {
                    let phase = words.next().unwrap_or("").to_string();
                    return BlockKind::PhaseState { enable: first == "enable", phase };
                }
                _ => {}
            }
        }
        // Phase handler without a scanned phase (shouldn't happen).
        let phase = self
            .features
            .schedules
            .iter()
            .find(|(_, phases, _)| phases.iter().any(|p| Some(p) == block.phase.as_ref()))
            .map(|_| block.phase.clone().unwrap_or_default())
            .unwrap_or_default();
        BlockKind::Phase { phase, startup: block.startup }
    }

    fn block_stmt(&self, block: &Block) -> Option<&Stmt> {
        // The single top-level statement whose span opens this block.
        let items = items_of_file_body(self);
        for item in items {
            if let Item::Stmt(stmt) = item {
                if stmt.span().line == block.open {
                    return Some(stmt);
                }
            }
        }
        None
    }

    fn block_params(&self, block: &Block) -> Vec<String> {
        let mut params = Vec::new();
        if let Some(stmt) = self.block_stmt(block) {
            match stmt {
                Stmt::On { params: ps, .. } | Stmt::Observe { params: ps, .. } => {
                    for p in ps {
                        params.push(p.name.value.clone());
                    }
                }
                _ => {}
            }
        }
        params
    }

    fn emit_body_at(&mut self, stmt: &Stmt, _block: &Block) -> Result<(), Diagnostics> {
        if let Stmt::On { body, .. } | Stmt::Observe { body, .. } = stmt {
            let items = body.clone();
            self.emit_items(&items)?;
        }
        Ok(())
    }

    fn emit_body_simple(&mut self, block: &Block) -> Result<(), Diagnostics> {
        if let Some(stmt) = self.block_stmt(block).cloned() {
            self.emit_body_at(&stmt, block)?;
        }
        Ok(())
    }

    fn emit_items(&mut self, items: &[Item]) -> Result<(), Diagnostics> {
        for item in items {
            if let Item::Stmt(stmt) = item {
                self.emit_stmt(stmt)?;
            }
        }
        Ok(())
    }

    fn emit_stmt(&mut self, stmt: &Stmt) -> Result<(), Diagnostics> {
        match stmt {
            Stmt::ForIn { names, iter, body, span } => match iter {
                ast::Iterator::Query { cached, terms, .. } => {
                    let chain = self.query_chain(terms, *cached);
                    let list = self.query_var_list(names, terms);
                    let open = format!("for {list} in {chain} do");
                    let body = body.clone();
                    let line = span.line;
                    // Open line may be preceded by `local x =` (cached query
                    // assigned to a local): check the source line.
                    let src_line = self.line_text(line);
                    let open = if src_line.trim_start().starts_with("local ") {
                        let var = src_line
                            .trim_start()
                            .strip_prefix("local ")
                            .and_then(|rest| rest.split('=').next())
                            .map(|v| v.trim().to_string())
                            .unwrap_or_default();
                        format!("local {var} = {chain}")
                    } else {
                        open
                    };
                    let prefix = self.take_prefix();
                    let full = match prefix {
                        Some(p) => format!("{p}; {open}"),
                        None => open,
                    };
                    self.write(line, &full, &[])?;
                    // Optional/unvalued-wildcard locals after the loop opens.
                    let extra = self.query_post_open(names, terms, &body);
                    if !extra.is_empty() {
                        // Spill onto the first free line after the open.
                        let mut at = line + 1;
                        while at < self.checked.len() && (self.checked[at] || self.reserved[at]) {
                            at += 1;
                        }
                        if at < self.checked.len() {
                            let mut existing = self.line_text(at);
                            if existing.trim().is_empty() {
                                existing = extra.join("; ");
                            } else {
                                existing = format!("{}; {}", extra.join("; "), existing);
                            }
                            write_line(self.out, at, &existing);
                        }
                    }
                    // Scope: bind names to components.
                    let mut inner = self.scope.clone();
                    inner.loop_entity = Some(names[0].value.clone());
                    let data_terms: Vec<&Term> = terms
                        .iter()
                        .filter(|t| {
                            !matches!(t.prefix, Some(TermPrefix::Without | TermPrefix::With))
                                && !(t.arg.is_some() && matches!(t.prefix, None) && false)
                        })
                        .filter(|t| {
                            // in-query data terms: required/read-only/wildcard/pair-filter
                            !matches!(t.prefix, Some(TermPrefix::Optional))
                        })
                        .collect();
                    let mut di = 1;
                    for term in data_terms {
                        if di >= names.len() {
                            break;
                        }
                        if term.arg.is_some() && matches!(term.prefix, None) {
                            // given-target pair: filter, no variable
                            continue;
                        }
                        inner
                            .loop_components
                            .insert(names[di].value.clone(), term.name.value.clone());
                        inner.bindings.insert(names[di].value.clone(), term.name.value.clone());
                        di += 1;
                    }
                    for n in names {
                        inner.entities.insert(n.value.clone());
                    }
                    let saved = std::mem::replace(&mut self.scope, inner);
                    self.emit_items(&body)?;
                    self.scope = saved;
                    let close_line = self.end_line(&span);
                    self.write(close_line, "end", &[])?;
                }
                ast::Iterator::Events { event, .. } => {
                    let name = if self.features.readers.len() == 1 {
                        "siteCursor".to_string()
                    } else {
                        self.site_counter += 1;
                        format!("siteCursor{}", self.site_counter)
                    };
                    let open = format!(
                        "for {} in {name}:iter() do",
                        names.iter().map(|n| n.value.clone()).collect::<Vec<_>>().join(", ")
                    );
                    let _ = event;
                    let body = body.clone();
                    let line = span.line;
                    let prefix = self.take_prefix();
                    let full = match prefix {
                        Some(p) => format!("{p}; {open}"),
                        None => open,
                    };
                    self.write(line, &full, &[])?;
                    self.emit_items(&body)?;
                    let close_line = self.end_line(&span);
                    self.write(close_line, "end", &[])?;
                }
                ast::Iterator::Expr(_) => {
                    // Verbatim Luau iterator: keep the source lines.
                    self.emit_verbatim_block(stmt)?;
                }
            },
            Stmt::Emit { event, body, .. } => {
                let entries = table_entries(body);
                let text = format!("events:post(\"{}\", {{ {} }})", event.value, entries);
                let prefix = self.take_prefix();
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(stmt.span().line, &full, &[])?;
            }
            Stmt::Entity { body, .. } => {
                self.emit_entity(stmt, body, None)?;
            }
            Stmt::Assign { target, op, value, span } => {
                self.emit_assign(target, *op, value, span.line)?;
            }
            Stmt::Local { name, value, span, .. } => {
                if let Some(Expr::Entity { body, .. }) = value {
                    self.emit_entity(stmt, body, Some(&name.value))?;
                } else if let Some(Expr::Query { cached, terms, .. }) = value {
                    let chain = self.query_chain(terms, *cached);
                    let text = format!("local {} = {chain}", name.value);
                    let prefix = self.take_prefix();
                    let full = match prefix {
                        Some(p) => format!("{p}; {text}"),
                        None => text,
                    };
                    self.write(span.line, &full, &[])?;
                } else {
                    // Verbatim (with possible entity-method rewrite inside).
                    let line = span.line;
                    let text = self.rewritten_line(line)?;
                    let prefix = self.take_prefix();
                    let full = match prefix {
                        Some(p) => format!("{p}; {text}"),
                        None => text,
                    };
                    self.write(line, &full, &[])?;
                    self.scope.locals.insert(name.value.clone());
                    if let Some(Expr::Entity { .. }) = value {
                        self.scope.entities.insert(name.value.clone());
                    }
                }
            }
            Stmt::Expr { expr, span } => {
                let line = span.line;
                let text = self.rewritten_line(line)?;
                let prefix = self.take_prefix();
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(line, &full, &[])?;
                let _ = expr;
            }
            Stmt::Function { name, .. } => {
                // Top-level function inside a handler is rare; keep verbatim.
                let _ = name;
                self.emit_verbatim_block(stmt)?;
            }
            _ => {
                // if/while/repeat/do/for-num/break/continue/return: verbatim
                // lines (open/close), rewriting inner statements that need it.
                if self.stmt_needs_rewrite(stmt) {
                    self.emit_verbatim_block(stmt)?;
                }
            }
        }
        Ok(())
    }

    /// The block-open prefix (D040 merge) is applied by `emit_block` on the
    /// open line itself; body statements never carry it.
    fn take_prefix(&mut self) -> Option<String> {
        self.prefix_taken = true;
        None
    }

    fn stmt_needs_rewrite(&self, stmt: &Stmt) -> bool {
        match stmt {
            Stmt::If { arms, otherwise, .. } => {
                arms.iter().any(|(_, body)| self.items_need_rewrite(body))
                    || otherwise.as_ref().map(|b| self.items_need_rewrite(b)).unwrap_or(false)
            }
            Stmt::While { body, .. }
            | Stmt::Repeat { body, .. }
            | Stmt::Do { body, .. }
            | Stmt::ForNum { body, .. } => self.items_need_rewrite(body),
            Stmt::ForIn { iter, body, .. } => {
                matches!(iter, ast::Iterator::Query { .. } | ast::Iterator::Events { .. })
                    || self.items_need_rewrite(body)
            }
            Stmt::Local { value, func, .. } => {
                matches!(value, Some(Expr::Entity { .. }))
                    || func.as_ref().map(|f| self.items_need_rewrite(&f.body)).unwrap_or(false)
                    || matches!(value, Some(Expr::Func { func, .. }) if self.items_need_rewrite(&func.body))
            }
            _ => false,
        }
    }

    fn items_need_rewrite(&self, items: &[Item]) -> bool {
        items.iter().any(|item| match item {
            Item::Stmt(stmt) => self.stmt_needs_rewrite(stmt) || matches!(stmt,
                Stmt::Emit { .. }
                    | Stmt::Entity { .. }
                    | Stmt::Assign { .. }
                    | Stmt::On { .. }
                    | Stmt::Observe { .. }
                    // Visited so `e.remove(...)` / `local x = e.get(...)`
                    // inside the block take the entity-method rewrite.
                    | Stmt::Expr { .. }
                    | Stmt::Local { .. }),
            Item::Decl(_) => false,
        })
    }

    /// Copy the source lines of a statement verbatim (its own lines only),
    /// recursing so rewritten inner statements overwrite theirs.
    fn emit_verbatim_block(&mut self, stmt: &Stmt) -> Result<(), Diagnostics> {
        let span = stmt.span();
        // Emit nested bodies first (their rewritten statements write their
        // lines), then ensure open/close lines keep their source text.
        match stmt {
            Stmt::If { arms, otherwise, .. } => {
                for (_, body) in arms {
                    self.emit_items(body)?;
                }
                if let Some(body) = otherwise {
                    self.emit_items(body)?;
                }
            }
            Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::Do { body, .. } | Stmt::ForNum { body, .. } => {
                self.emit_items(body)?;
            }
            Stmt::ForIn { body, .. } => {
                self.emit_items(body)?;
            }
            Stmt::Local { value, func, .. } => {
                if let Some(Expr::Func { func, .. }) = value {
                    self.emit_items(&func.body)?;
                }
                if let Some(func) = func {
                    self.emit_items(&func.body)?;
                }
            }
            Stmt::Function { func, .. } => {
                self.emit_items(&func.body)?;
            }
            _ => {}
        }
        // The open line: keep source unless a rewrite already wrote it.
        let open_line = span.line;
        if let Some(cur) = self.out.get(open_line - 1) {
            if *cur != self.line_text(open_line) {
                return Ok(()); // rewritten already
            }
        }
        // Nothing to do: verbatim base already holds the source text.
        Ok(())
    }

    /// Re-emit one source line with entity-method / binding rewrites.
    fn rewritten_line(&mut self, line: usize) -> Result<String, Diagnostics> {
        let text = self.line_text(line);
        // Targeted textual rewrites for the common golden shapes:
        // `x.set(T, v)` -> `world:set(x, T, v)` etc. when `x` is an entity
        // or loop variable.
        let mut result = text.clone();
        for name in self.entity_names() {
            for method in ["set", "add", "remove", "get", "has", "despawn", "kill"] {
                let patterns = [
                    format!("{name}.{method}("),
                    format!("{name}:{method}("),
                ];
                for pat in patterns {
                    if result.contains(&pat) {
                        result = rewrite_method_call(&result, &name, method);
                    }
                }
            }
            // D022: destroy listeners run immediately before the explicit
            // despawn (`world:delete(...)`) — once per entity name, after
            // all method rewrites have landed.
            if self.features.lifecycle_destroy {
                let had_despawn = ["despawn", "kill"].iter().any(|m| {
                    [format!("{name}.{m}("), format!("{name}:{m}(")]
                        .iter()
                        .any(|pat| text.contains(pat))
                });
                let needle = format!("world:delete({name})");
                if had_despawn && result.contains(&needle) {
                    result = result.replace(
                        &needle,
                        &format!("for _, fn in destroyListeners do fn({name}) end; {needle}"),
                    );
                }
            }
        }
        Ok(result)
    }

    fn entity_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.scope.entities.iter().cloned().collect();
        names.extend(self.scope.locals.iter().cloned().filter(|l| self.scope.entities.contains(l)));
        names.sort();
        names.dedup();
        names
    }

    fn emit_assign(&mut self, target: &Expr, op: ast::AssignOp, value: &Expr, line: usize) -> Result<(), Diagnostics> {
        let src_line = self.line_text(line);
        // Field/index targets: verbatim (in-place table mutation, Q2).
        if matches!(target, Expr::Index { .. }) {
            let prefix = self.take_prefix();
            let text = self.rewritten_line(line)?;
            let full = match prefix {
                Some(p) => format!("{p}; {text}"),
                None => text,
            };
            self.write(line, &full, &[])?;
            return Ok(());
        }
        let name = match target {
            Expr::Lit { text, .. } => text.clone(),
            _ => {
                let prefix = self.take_prefix();
                let text = self.rewritten_line(line)?;
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(line, &full, &[])?;
                return Ok(());
            }
        };
        let component = self
            .scope
            .loop_components
            .get(&name)
            .cloned()
            .or_else(|| self.scope.bindings.get(&name).cloned());
        let entity = self.scope.loop_entity.clone();
        match (component, entity, op) {
            (Some(component), Some(entity), ast::AssignOp::Set) => {
                let value_text = self.expr_text(value);
                let text = format!("{name} = {value_text}; world:set({entity}, {component}, {name})");
                let prefix = self.take_prefix();
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(line, &full, &[])?;
            }
            (Some(component), Some(entity), other) => {
                let op_text = match other {
                    ast::AssignOp::Add => "+",
                    ast::AssignOp::Sub => "-",
                    ast::AssignOp::Mul => "*",
                    ast::AssignOp::Div => "/",
                    ast::AssignOp::Pow => "^",
                    ast::AssignOp::Concat => "..",
                    ast::AssignOp::Mod => "%",
                    ast::AssignOp::Set => "=",
                };
                let value_text = self.expr_text(value);
                let text = format!(
                    "{name} = {name} {op_text} {value_text}; world:set({entity}, {component}, {name})"
                );
                let prefix = self.take_prefix();
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(line, &full, &[])?;
            }
            _ => {
                // Not a loop binding: verbatim.
                let prefix = self.take_prefix();
                let text = self.rewritten_line(line)?;
                let full = match prefix {
                    Some(p) => format!("{p}; {text}"),
                    None => text,
                };
                self.write(line, &full, &[])?;
                let _ = src_line;
            }
        }
        Ok(())
    }

    fn emit_entity(&mut self, stmt: &Stmt, body: &[BodyItem], local: Option<&str>) -> Result<(), Diagnostics> {
        let span = stmt.span();
        let line = span.line;
        let var = local
            .map(|s| s.to_string())
            .or_else(|| match stmt {
                Stmt::Local { name, .. } => Some(name.value.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "_e".to_string());
        let mut lines: Vec<String> = Vec::new();
        let mut first = format!("local {var} = world:entity()");
        let mut joins: Vec<String> = Vec::new();
        for item in body {
            match &item.kind {
                BodyItemKind::Assign { name, value } => {
                    let v = self.expr_text(value);
                    joins.push(format!("world:set({var}, {}, {v})", name.value));
                }
                BodyItemKind::Bare { name } => {
                    joins.push(format!("world:add({var}, {})", name.value));
                }
                BodyItemKind::RelationCall { name, arg } => {
                    let pair = self.pair_expr(name, arg);
                    joins.push(format!("world:add({var}, {pair})"));
                }
                BodyItemKind::RelationAssign { name, arg, value } => {
                    let pair = self.pair_expr(name, arg);
                    let v = self.expr_text(value);
                    joins.push(format!("world:set({var}, {pair}, {v})"));
                }
                BodyItemKind::TypedField { .. } => {}
            }
        }
        // Construct listeners fire after composition (D022).
        if self.features.lifecycle_construct {
            joins.push(format!("for _, fn in constructListeners do fn({var}) end"));
        }
        if !joins.is_empty() {
            first.push_str(&format!("; {}", joins.join("; ")));
        }
        lines.push(first.clone());
        // One source line for the whole statement -> one output line (D029).
        // Multi-line statements: field lines map to their set/add.
        let src_line_count = self.end_line(&span).saturating_sub(span.line) + 1;
        if src_line_count > 1 {
            // Distribute: open line keeps entity() + first field join; each
            // further field line maps to its own source field line.
            let mut per_line: Vec<String> = vec![format!("local {var} = world:entity()")];
            for item in body {
                match &item.kind {
                    BodyItemKind::Assign { name, value } => {
                        let v = self.expr_text(value);
                        per_line.push(format!("world:set({var}, {}, {v})", name.value));
                    }
                    BodyItemKind::Bare { name } => {
                        per_line.push(format!("world:add({var}, {})", name.value));
                    }
                    BodyItemKind::RelationCall { name, arg } => {
                        let pair = self.pair_expr(name, arg);
                        per_line.push(format!("world:add({var}, {pair})"));
                    }
                    BodyItemKind::RelationAssign { name, arg, value } => {
                        let pair = self.pair_expr(name, arg);
                        let v = self.expr_text(value);
                        per_line.push(format!("world:set({var}, {pair}, {v})"));
                    }
                    BodyItemKind::TypedField { .. } => {}
                }
            }
            if self.features.lifecycle_construct {
                per_line.push(format!("for _, fn in constructListeners do fn({var}) end"));
            }
            // Clear the whole construct (the Maple body is not Luau), then
            // write the open line with entity(); each field lands on the
            // source field's own line.
            for l in line..=self.end_line(&span) {
                if l <= self.out.len() {
                    write_line(self.out, l, "");
                }
            }
            write_line(self.out, line, &per_line[0]);
            let mut idx = 1;
            for item in body {
                if idx >= per_line.len() {
                    break;
                }
                let target = item.span.line;
                if target == line {
                    // one-line body already handled
                    continue;
                }
                if idx < per_line.len() {
                    // Merge onto the field's line (it may carry a comment
                    // tail; keep it simple: overwrite).
                    write_line(self.out, target, &per_line[idx]);
                    idx += 1;
                }
            }
            // Remaining joins (lifecycle) spill onto free lines after the
            // construct's last line.
            while idx < per_line.len() {
                let mut at = self.end_line(&span) + 1;
                while at < self.checked.len() && (self.checked[at] || self.reserved[at]) {
                    at += 1;
                }
                if at >= self.checked.len() {
                    break;
                }
                write_line(self.out, at, &per_line[idx]);
                idx += 1;
            }
        } else {
            let prefix = self.take_prefix();
            let full = match prefix {
                Some(p) => format!("{p}; {first}"),
                None => first,
            };
            self.write(line, &full, &[])?;
        }
        self.scope.entities.insert(var.clone());
        self.scope.locals.insert(var);
        Ok(())
    }

    fn pair_expr(&self, name: &Spanned<String>, arg: &ast::RelationArg) -> String {
        match arg {
            ast::RelationArg::Expr(e) => format!("jecs.pair({}, {})", name.value, self.expr_text(e)),
            ast::RelationArg::Wildcard(_) => format!("jecs.pair({}, jecs.w)", name.value),
        }
    }

    /// Source text of an expression (verbatim slice).
    fn expr_text(&self, expr: &Expr) -> String {
        let span = expr.span();
        if span.start == 0 && span.end == 0 {
            return String::new();
        }
        let source = self.src.join("\n");
        source.get(span.start..span.end).unwrap_or_default().to_string()
    }

    fn query_chain(&self, terms: &[Term], cached: bool) -> String {
        let mut positives: Vec<String> = Vec::new();
        let mut modifiers: Vec<String> = Vec::new();
        for t in terms {
            match t.prefix {
                Some(TermPrefix::Without) => modifiers.push(format!(":without({})", t.name.value)),
                Some(TermPrefix::With) => modifiers.push(format!(":with({})", t.name.value)),
                Some(TermPrefix::Optional) => {}
                _ => {
                    if t.arg.is_some() {
                        positives.push(self.term_pair(t));
                    } else {
                        positives.push(t.name.value.clone());
                    }
                }
            }
        }
        let mut chain = format!("world:query({})", positives.join(", "));
        chain.push_str(&modifiers.join(""));
        if cached {
            chain.push_str(":cached()");
        }
        chain
    }

    fn term_pair(&self, t: &Term) -> String {
        match &t.arg {
            Some(ast::RelationArg::Expr(e)) => format!("jecs.pair({}, {})", t.name.value, self.expr_text(e)),
            Some(ast::RelationArg::Wildcard(_)) => format!("jecs.pair({}, jecs.w)", t.name.value),
            None => t.name.value.clone(),
        }
    }

    /// The `for` variable list: `e` + one per in-query data term, `_` padding
    /// for unbound slots (SPEC §4.4).
    fn query_var_list(&self, names: &[Spanned<String>], terms: &[Term]) -> String {
        let mut list = vec![names[0].value.clone()];
        let mut di = 1;
        for t in terms {
            match t.prefix {
                Some(TermPrefix::Without | TermPrefix::With | TermPrefix::Optional) => continue,
                _ => {}
            }
            // Given-target pairs and bare tags/filters carry no variable.
            let carries = if t.arg.is_some() {
                // pair: wildcard carries; given-target does not
                matches!(t.arg, Some(ast::RelationArg::Wildcard(_)))
            } else {
                // components/tags: tags are filters — detect via declared tags?
                // Codegen cannot tell tags from components textually here;
                // the source's variable list is the contract (O-21): a name
                // exists iff the term carries data. Use the source names.
                true
            };
            if carries && di < names.len() {
                list.push(names[di].value.clone());
                di += 1;
            } else if !carries {
                // unbound slot before bound ones -> `_` when a later name exists
                if di < names.len() {
                    list.push("_".to_string());
                }
            }
        }
        // Trailing names not consumed (optional-derived or padding): keep as-is.
        while di < names.len() {
            list.push(names[di].value.clone());
            di += 1;
        }
        list.join(", ")
    }

    /// `local x = world:get(e, T)` lines for optional terms (SPEC §4.4).
    fn query_post_open(&self, _names: &[Spanned<String>], terms: &[Term], _body: &[Item]) -> Vec<String> {
        let mut lines = Vec::new();
        let mut used: HashSet<String> = HashSet::new();
        for t in terms {
            if matches!(t.prefix, Some(TermPrefix::Optional)) {
                let base = lower_first(&t.name.value);
                let mut name = base.clone();
                let mut i = 2;
                while used.contains(&name) {
                    name = format!("{base}{i}");
                    i += 1;
                }
                used.insert(name.clone());
                let entity = self.scope.loop_entity.clone().unwrap_or_else(|| "e".into());
                lines.push(format!("local {name} = world:get({entity}, {})", t.name.value));
            }
        }
        lines
    }

    fn emit_observe(&mut self, block: &Block, prefix: Option<String>) -> Result<(), Diagnostics> {
        let line = block.open;
        let stmt = match self.block_stmt(block) {
            Some(s) => s.clone(),
            None => return Ok(()),
        };
        let (enter, terms, params, body) = match &stmt {
            Stmt::Observe { enter, query, params, body, .. } => (*enter, query.clone(), params.clone(), body.clone()),
            _ => return Ok(()),
        };
        self.obs_counter += 1;
        let var = format!("obs{}", self.obs_counter);
        let positives: Vec<String> = terms
            .iter()
            .filter(|t| !matches!(t.prefix, Some(TermPrefix::Without | TermPrefix::With | TermPrefix::Optional)))
            .map(|t| {
                if t.arg.is_some() {
                    self.term_pair(t)
                } else {
                    t.name.value.clone()
                }
            })
            .collect();
        let excluded: Vec<String> = terms
            .iter()
            .filter(|t| matches!(t.prefix, Some(TermPrefix::Without)))
            .map(|t| t.name.value.clone())
            .collect();
        let mut open = format!(
            "local {var} = Observer.new(world, {{ {} }}, {{",
            positives.join(", ")
        );
        if let Some(p) = prefix {
            open = format!("{p}; {open}");
        }
        let param_names: Vec<String> = params.iter().map(|p| p.name.value.clone()).collect();
        let binds = observe_binds(&param_names, &terms);
        // The runtime passes only the entity (Q11): the emitted function
        // takes the first source param; the rest are bound by world:get.
        let sig = param_names
            .first()
            .map(|p| format!("{p}: any"))
            .unwrap_or_else(|| "e: any".to_string());
        let body_text = body_lines(&body, &self.src);
        let excluded_entry = if excluded.is_empty() {
            String::new()
        } else {
            format!("excluded = {{ {} }}, ", excluded.join(", "))
        };
        let head = |prefix: &str, binds: &[String], body_text: &[String], sig: &str| -> String {
            let mut text = format!("{prefix} = function({sig})");
            if !binds.is_empty() {
                text.push_str(&format!(" {}", binds.join("; ")));
            }
            if !body_text.is_empty() {
                text.push_str(&format!("; {}", body_text.join("; ")));
            }
            text.push_str(" end");
            text
        };
        if body_text.is_empty() {
            // Comment-only / empty body (golden19): everything fits the
            // one-line table shape.
            let mut tail: Vec<String> = Vec::new();
            if !excluded.is_empty() {
                tail.push(format!("excluded = {{ {} }},", excluded.join(", ")));
            }
            let on_enter = if enter {
                format!("{},", head("onEnter", &binds, &body_text, &sig))
            } else {
                "onEnter = function() end,".to_string()
            };
            let on_leave = if !enter {
                head("onLeave", &binds, &body_text, &sig)
            } else {
                "onLeave = function() end".to_string()
            };
            tail.push(on_enter);
            tail.push(format!("{on_leave} }})"));
            // Table entries: join with spaces when a free line is missing
            // (never `; ` inside a table constructor).
            self.write_joined(line, &open, &tail, " ")?;
            // The source `end` has no counterpart once the statement fits
            // on fewer lines; clear it (keyword-only lines are unchecked).
            if block.close > line
                && self.out.get(block.close - 1).map(|s| s.trim()) == Some("end")
            {
                write_line(self.out, block.close, "");
            }
            return Ok(());
        }
        // Statement body: span the closure across the source lines — the
        // open line carries the head + param binds, the statements stay on
        // their own lines (rewritten in place), and the source `end` line
        // carries the close. Joining the statements into the open line
        // would leave them duplicated (and out of scope) below.
        let open_line = if enter {
            format!(
                "{open} {excluded_entry}onEnter = function({sig}) {}",
                binds.join("; ")
            )
        } else {
            format!(
                "{open} {excluded_entry}onEnter = function() end, onLeave = function({sig}) {}",
                binds.join("; ")
            )
        };
        write_line(self.out, line, &open_line);
        self.emit_items(&body)?;
        let close = if enter {
            "end, onLeave = function() end })".to_string()
        } else {
            "end })".to_string()
        };
        write_line(self.out, block.close, &close);
        Ok(())
    }
}

fn lower_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn hook_signature(params: &[String], want: usize) -> String {
    // jecs delivers (e, id, value) for added/changed; map source params.
    let mut parts: Vec<String> = Vec::new();
    if params.is_empty() {
        parts.push("e: any".to_string());
        if want >= 3 {
            parts.push("_id: any".to_string());
            parts.push("value: any".to_string());
        }
    } else {
        parts.push(format!("{}: any", params[0]));
        if want >= 3 {
            parts.push("_id: any".to_string());
            for p in params.iter().skip(1) {
                parts.push(p.clone());
            }
            if parts.len() == 2 {
                parts.push("value: any".to_string());
            }
        }
    }
    parts.join(", ")
}

fn observe_binds(params: &[String], terms: &[Term]) -> Vec<String> {
    let mut binds = Vec::new();
    let data: Vec<&Term> = terms
        .iter()
        .filter(|t| !matches!(t.prefix, Some(TermPrefix::Without | TermPrefix::With)))
        .collect();
    for (i, p) in params.iter().enumerate().skip(1) {
        if let Some(term) = data.get(i - 1) {
            binds.push(format!("local {p} = world:get(e, {})", term.name.value));
        }
    }
    binds
}

fn body_lines(items: &[Item], src: &[&str]) -> Vec<String> {
    // Source text of body statements (comments are not items, so a
    // comment-only body yields no lines).
    let joined = src.join("\n");
    let mut lines = Vec::new();
    for item in items {
        if let Item::Stmt(stmt) = item {
            let span = stmt.span();
            let text = joined.get(span.start..span.end).unwrap_or("").trim().to_string();
            if !text.is_empty() {
                lines.push(text.replace('\n', "; "));
            }
        }
    }
    lines
}

fn table_entries(body: &[BodyItem]) -> String {
    let mut parts = Vec::new();
    for item in body {
        match &item.kind {
            BodyItemKind::Assign { name, value } => {
                parts.push(format!("{} = {}", name.value, entry_value(value)));
            }
            BodyItemKind::Bare { name } => parts.push(name.value.clone()),
            BodyItemKind::RelationCall { name, arg } => {
                let v = match arg {
                    ast::RelationArg::Expr(e) => expr_source(e),
                    ast::RelationArg::Wildcard(_) => "_".to_string(),
                };
                parts.push(format!("{} = {}", name.value, v));
            }
            BodyItemKind::RelationAssign { name, arg, value } => {
                let v = match arg {
                    ast::RelationArg::Expr(e) => expr_source(e),
                    ast::RelationArg::Wildcard(_) => "_".to_string(),
                };
                parts.push(format!("{} = {} = {}", name.value, v, entry_value(value)));
            }
            BodyItemKind::TypedField { name, .. } => parts.push(format!("{} = nil", name.value)),
        }
    }
    parts.join(", ")
}

fn entry_value(expr: &Expr) -> String {
    expr_source(expr)
}

fn expr_source(expr: &Expr) -> String {
    // Fallback: debug-print-free reconstruction via span is unavailable
    // without the source; callers pass source-backed text where it matters.
    match expr {
        Expr::Lit { text, .. } => text.clone(),
        Expr::Binary { lhs, op, rhs, .. } => format!("{} {} {}", expr_source(lhs), op, expr_source(rhs)),
        Expr::Unary { op, operand, .. } => format!("{op}{}", expr_source(operand)),
        Expr::Call { callee, args, .. } => format!(
            "{}({})",
            expr_source(callee),
            args.iter().map(expr_source).collect::<Vec<_>>().join(", ")
        ),
        Expr::Index { base, key, method, .. } => {
            if *method {
                format!("{}:{}", expr_source(base), expr_source(key))
            } else {
                format!("{}.{}", expr_source(base), expr_source(key))
            }
        }
        Expr::Paren { inner, .. } => format!("({})", expr_source(inner)),
        Expr::Table { entries, .. } => format!(
            "{{ {} }}",
            entries
                .iter()
                .map(|e| match e {
                    ast::TableEntry::Pair { key, value } => match key {
                        Expr::Lit { text, .. } if text.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                            && !is_keyword(text) =>
                            format!("{} = {}", text, expr_source(value)),
                        other => format!("[{}] = {}", expr_source(other), expr_source(value)),
                    },
                    ast::TableEntry::Value(v) => expr_source(v),
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::Func { .. } => "function() end".to_string(),
        _ => String::from("nil"),
    }
}

/// Rewrite `name.method(...)` calls to `world:method(name, ...)`
/// (`despawn`/`kill` are `world:delete(name)` — Q7).
fn rewrite_method_call(text: &str, name: &str, method: &str) -> String {
    let world_method = match method {
        "despawn" | "kill" => "delete",
        other => other,
    };
    let mut out = String::new();
    let mut rest = text;
    let patterns = [format!("{name}.{method}("), format!("{name}:{method}(")];
    loop {
        let next = patterns
            .iter()
            .filter_map(|p| rest.find(p.as_str()).map(|i| (i, p.len())))
            .min_by_key(|(i, _)| *i);
        match next {
            Some((idx, plen)) => {
                out.push_str(&rest[..idx]);
                let tail = &rest[idx + plen..];
                if let Some(stripped) = tail.strip_prefix(')') {
                    out.push_str(&format!("world:{world_method}({name})"));
                    rest = stripped;
                } else {
                    out.push_str(&format!("world:{world_method}({name}, "));
                    rest = tail;
                }
            }
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// File-body helpers (the emitter holds the parsed file only through blocks)
// ---------------------------------------------------------------------------

fn items_of_file_body<'a>(e: &Emitter<'a>) -> Vec<&'a Item> {
    e.top_items.iter().collect()
}

use std::path::Path;

enum BlockKind {
    Phase { phase: String, startup: bool },
    HookAdd { component: String },
    HookRemove { component: String },
    HookChange { component: String },
    Lifecycle { verb: String },
    PhaseState { enable: bool, phase: String },
    Observe,
}

// ---------------------------------------------------------------------------
// Project documents: split on `-- ==== FILE:` markers, parse per chunk,
// shift spans into document coordinates (D039's Round 0 format — not new
// syntax; single files pass through as one unit).
// ---------------------------------------------------------------------------

pub struct SourceUnit<'a> {
    pub name: String,
    pub text: &'a str,
    /// 1-based document line where this unit starts.
    pub start_line: usize,
    /// Byte offset of the unit's first byte in the document.
    pub start_byte: usize,
}

const FILE_MARKER: &str = "-- ==== FILE:";

/// Split a project document into its `-- ==== FILE:` units. Everything
/// before the first marker belongs to the first unit (header comments).
pub fn split_document(source: &str) -> Vec<SourceUnit<'_>> {
    let mut units = Vec::new();
    let mut current_name = "input.mple".to_string();
    let mut current_start_line = 1usize;
    let mut current_start_byte = 0usize;
    let mut current_text_start = 0usize;
    let mut byte = 0usize;
    let mut seen_marker = false;
    for (index, line) in source.split('\n').enumerate() {
        let line_no = index + 1;
        let line_start = byte;
        let line_len = line.len() + 1; // + '\n' (last line may lack it; clamp below)
        if line.starts_with(FILE_MARKER) {
            if seen_marker || line_no > 1 {
                // close the previous unit (text up to this line's start)
                let end = line_start;
                units.push(SourceUnit {
                    name: std::mem::replace(&mut current_name, marker_name(line)),
                    text: &source[current_text_start..end],
                    start_line: current_start_line,
                    start_byte: current_start_byte,
                });
                current_start_line = line_no;
                current_start_byte = line_start;
                current_text_start = line_start;
            } else {
                // first marker: the unit still starts at byte 0 (preamble)
                current_name = marker_name(line);
                seen_marker = true;
            }
            if line_no == 1 {
                seen_marker = true;
            }
        }
        byte += line_len;
    }
    units.push(SourceUnit {
        name: current_name,
        text: &source[current_text_start..],
        start_line: current_start_line,
        start_byte: current_start_byte,
    });
    units
}

fn marker_name(line: &str) -> String {
    line.trim_start()
        .trim_start_matches(FILE_MARKER)
        .split_whitespace()
        .next()
        .unwrap_or("file.mple")
        .to_string()
}

#[derive(Debug)]
pub struct ProjectTree {
    pub side: Option<ast::SideMarker>,
    pub code: Vec<ast::Item>,
    pub schedule: Vec<ast::ScheduleStmt>,
    pub worlds: Vec<ast::WorldDecl>,
}

/// Parse a whole project: a single `.mple` file or a `-- ==== FILE:`
/// document. All spans (and any diagnostics) are shifted into document
/// coordinates so emission and `checkLines` share one line space.
pub fn parse_project(source: &str, path: &std::path::Path) -> Result<ProjectTree, Diagnostics> {
    let units = split_document(source);
    let mut tree = ProjectTree {
        side: None,
        code: Vec::new(),
        schedule: Vec::new(),
        worlds: Vec::new(),
    };
    for unit in &units {
        let line_offset = unit.start_line - 1;
        match crate::parser::parse(path, unit.text) {
            Ok(mut file) => {
                file.shift(unit.start_byte, line_offset);
                match &mut file.body {
                    FileBody::Code(items) => {
                        if tree.side.is_none() {
                            tree.side = file.side.clone();
                        }
                        tree.code.append(items);
                    }
                    FileBody::Schedule(stmts) => tree.schedule.append(stmts),
                    FileBody::World(worlds) => tree.worlds.append(worlds),
                }
            }
            Err(mut diags) => {
                for d in &mut diags.0 {
                    d.span.shift(unit.start_byte, line_offset);
                }
                return Err(diags);
            }
        }
    }
    Ok(tree)
}
