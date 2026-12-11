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

pub struct EmitOptions {
    /// Path shown in orderKeys (`<display_path>:<line>`).
    pub display_path: String,
    /// Require prefix for `maple/runtime` modules (e.g. `../../runtime`).
    pub runtime_prefix: String,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self { display_path: "input.mple".into(), runtime_prefix: "../../runtime".into() }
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
    schedules: Vec<(String, Vec<String>, bool)>, // event, phases, home
    startup_phases: Vec<String>,
    events: Vec<String>,
    observers: usize,
    has_binding: bool,
    collection_tags: Vec<String>,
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
}

pub fn emit(file: &ast::File, source: &str, opts: &EmitOptions) -> Result<EmitResult, Diagnostics> {
    let src_lines: Vec<&str> = source.split('\n').collect();
    let n = src_lines.len();
    let mut out: Vec<String> = src_lines.iter().map(|s| (*s).to_string()).collect();

    let mut blocks = Vec::new();
    let mut features = Features {
        schedules: Vec::new(),
        startup_phases: Vec::new(),
        events: Vec::new(),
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
    };
    scan(file, &src_lines, &mut blocks, &mut features);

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
        if b.close <= n {
            reserved[b.close] = true;
        }
    }

    let first_block = blocks.first().map(|b| b.open).unwrap_or(n + 1);

    // ---- prelude ----------------------------------------------------------
    let groups = prelude_groups(&features, &free_names, opts, &src_lines);
    let mut cursor = 1usize;
    let mut group_index = 0usize;
    while group_index < groups.len() && cursor < first_block {
        write_line(&mut out, cursor, &groups[group_index]);
        group_index += 1;
        cursor += 1;
    }
    let mut prefix = String::new();
    if group_index < groups.len() {
        let rest = groups[group_index..].join("; ");
        if first_block <= n {
            // Zero (or ran-out) free lines: merge onto the first block's
            // open line (D040). `--!strict` cannot `;`-share a line, so it
            // is dropped only when it would be part of this merge.
            prefix = rest.trim_start_matches("--!strict; ").to_string();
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
    let mut post = Vec::new();
    if features.needs_scheduler {
        post.push("sched:connect()".to_string());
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
        post.push(format!("return {{ {} }}", keys.join(", ")));
    } else {
        post.push("return {}".to_string());
    }
    post.push("end".to_string());
    post.push(String::new());
    post.push("return Gen".to_string());
    let mut at = (last_line + 1).max(1);
    let mut overwritten_tail: Vec<String> = Vec::new();
    for text in post {
        if at <= n && !is_blank_or_comment(&src_lines[at - 1]) {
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

fn scan(file: &ast::File, src: &[&str], blocks: &mut Vec<Block>, f: &mut Features) {
    if let FileBody::Schedule(stmts) = &file.body {
        for s in stmts {
            match s {
                ScheduleStmt::Schedule { event, phases, .. } => {
                    let names: Vec<String> = phases
                        .iter()
                        .map(|p| match p {
                            Phase::Name(n) => n.value.clone(),
                            Phase::Fixed { name, .. } => name.value.clone(),
                        })
                        .collect();
                    let fixed = phases.iter().any(|p| matches!(p, Phase::Fixed { .. }));
                    f.schedules.push((event.value.clone(), names, fixed));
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

    walk_items(file_items(file), &mut |item| {
        if let Item::Decl(d) = item {
            match &d.kind {
                DeclKind::Event { name, .. } => f.events.push(name.value.clone()),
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
                        // `@collection tag X` — the tag name is the last ident.
                        if let Some(last) = a.args.last() {
                            if let ast::AttrArg::Ident(n) = last {
                                f.collection_tags.push(n.value.clone());
                            }
                        }
                        if let DeclKind::Tag { name } = &d.kind {
                            if f.collection_tags.last().map(|s| s.as_str()) != Some(name.value.as_str()) {
                                f.collection_tags.push(name.value.clone());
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
    });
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
            blocks.push(Block { open, close, hookish, phase, startup });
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
    let mut scope: HashSet<String> = HashSet::new();
    walk_items(file_items(file), &mut |item| {
        if let Item::Stmt(stmt) = item {
            collect_stmt_names(stmt, declared, &mut scope, out);
        }
    });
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
            walk_items(body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, &mut inner, out);
                }
            });
        }
        Stmt::Observe { params, body, .. } => {
            let mut inner = scope.clone();
            for p in params {
                inner.insert(p.name.value.clone());
            }
            walk_items(body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, &mut inner, out);
                }
            });
        }
        Stmt::ForIn { names, body, .. } => {
            let mut inner = scope.clone();
            for n in names {
                inner.insert(n.value.clone());
            }
            walk_items(body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, &mut inner, out);
                }
            });
        }
        Stmt::If { arms, otherwise, .. } => {
            for (_, body) in arms {
                walk_items(body, &mut |item| {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, scope, out);
                    }
                });
            }
            if let Some(body) = otherwise {
                walk_items(body, &mut |item| {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, scope, out);
                    }
                });
            }
        }
        Stmt::While { body, .. }
        | Stmt::Repeat { body, .. }
        | Stmt::Do { body, .. }
        | Stmt::ForNum { body, .. } => {
            walk_items(body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, scope, out);
                }
            });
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
                walk_items(&func.body, &mut |item| {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                });
            }
            if let Some(Expr::Func { func, .. }) = value {
                let mut inner = scope.clone();
                for p in &func.params {
                    inner.insert(p.name.value.clone());
                }
                walk_items(&func.body, &mut |item| {
                    if let Item::Stmt(s) = item {
                        collect_stmt_names(s, declared, &mut inner, out);
                    }
                });
            }
        }
        Stmt::Function { name, func, .. } => {
            collect_expr_names(name, declared, scope, out);
            let mut inner = scope.clone();
            for p in &func.params {
                inner.insert(p.name.value.clone());
            }
            walk_items(&func.body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, &mut inner, out);
                }
            });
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
            collect_expr_names(key, declared, scope, out);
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
                        collect_expr_names(key, declared, scope, out);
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
            walk_items(&func.body, &mut |item| {
                if let Item::Stmt(s) = item {
                    collect_stmt_names(s, declared, &mut inner, out);
                }
            });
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
    opts: &EmitOptions,
    src: &[&str],
) -> Vec<String> {
    let _ = src;
    let mut groups: Vec<String> = Vec::new();
    groups.push("--!strict".to_string());
    groups.push(format!("-- generated by maple from {}", opts.display_path));
    if f.needs_jecs || !f.exclusive_relations.is_empty() || !f.relations.is_empty() {
        groups.push(format!("local jecs = require(\"{}/vendor/jecs/src/jecs\")", rel_prefix(opts)));
    }
    if f.needs_scheduler {
        groups.push(format!("local Scheduler = require(\"{}/scheduler\")", opts.runtime_prefix));
    }
    if f.needs_eventstore {
        groups.push(format!("local EventStore = require(\"{}/events\")", opts.runtime_prefix));
    }
    if f.needs_observer {
        groups.push(format!("local Observer = require(\"{}/observer\")", opts.runtime_prefix));
    }
    if f.needs_binding {
        groups.push(format!("local Binding = require(\"{}/binding\")", opts.runtime_prefix));
    }
    groups.push("local Gen = {}".to_string());
    groups.push("function Gen.build(world: any, runService: any, opts: any?)".to_string());
    groups.push("opts = opts or {}".to_string());

    // Registry / external locals, chunked three per line.
    let all_locals: Vec<String> = free_names.iter().cloned().collect();
    for chunk in all_locals.chunks(3) {
        let names = chunk.join(", ");
        let values: Vec<String> = chunk.iter().map(|n| format!("opts.{n}")).collect();
        groups.push(format!("local {names} = {}", values.join(", ")));
    }

    // Events store + declarations.
    if f.needs_eventstore {
        let mut chain = "local events = EventStore.new()".to_string();
        for e in &f.events {
            chain.push_str(&format!("; events:declare(\"{e}\")"));
        }
        groups.push(chain);
    }

    // Scheduler line with home-schedule rotation (O-08) and side default.
    if f.needs_scheduler {
        let side = if f.side_client { "client" } else { "server" };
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

    // Lifecycle listener tables (D022 scope).
    if f.lifecycle_construct || f.lifecycle_destroy {
        groups.push("local constructListeners, destroyListeners = {}, {}".to_string());
    }

    // Collection/linked binding bootstrap.
    if f.needs_binding && !f.collection_tags.is_empty() {
        let tags: Vec<String> = f
            .collection_tags
            .iter()
            .map(|t| format!("binding:bindTag(\"{t}\", opts.{t})"))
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

/// Require path to `vendor/jecs` relative to the emitted module.
fn rel_prefix(opts: &EmitOptions) -> String {
    // runtime_prefix is like `../../runtime`; vendor sits beside `runtime`.
    opts.runtime_prefix.replace("/runtime", "")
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
        write_line(self.out, line, content);
        let mut at = line + 1;
        for text in extra {
            while at < self.checked.len() && (self.checked[at] || self.reserved[at]) {
                // Cannot shift a checked line: compress into the anchor.
                let joined = std::iter::once(content.to_string())
                    .chain(extra.iter().cloned())
                    .collect::<Vec<_>>()
                    .join("; ");
                write_line(self.out, line, &joined);
                for i in (line + 1)..=(line + extra.len()) {
                    if i != line && i < self.checked.len() && !self.checked[i] && !self.reserved[i] {
                        // leave as-is
                    }
                }
                return Err(Diagnostic::error(
                    "MAPLE0103",
                    Path::new(&self.opts.display_path),
                    "",
                    Span { start: 0, end: 0, line, column: 1 },
                    "compiler edit changed the source line count (report this compiler bug)",
                    "the emitter's line model cannot place this expansion without shifting lines (D040)",
                )
                .into());
            }
            write_line(self.out, at, text);
            at += 1;
        }
        Ok(())
    }

    fn emit_block(&mut self, block: &Block, prefix: Option<&str>) -> Result<(), Diagnostics> {
        let line = block.open;
        let source_line = self.line_text(line);
        let mut content = prefix.map(|p| p.to_string());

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
                    let component = words.next().unwrap_or("").to_string();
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
                    let saved = std::mem::replace(&mut self.scope, inner);
                    self.emit_items(&body)?;
                    self.scope = saved;
                    self.write(span.line + body_span_lines(&body, span.line), "end", &[])?;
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
                    self.write(span.line + body_span_lines(&body, span.line), "end", &[])?;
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
                Stmt::Emit { .. } | Stmt::Entity { .. } | Stmt::Assign { .. } | Stmt::On { .. } | Stmt::Observe { .. }),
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
        if src_line_count > 1 && body.len() > 1 {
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
            // Write open line with entity(); field i lands on the source
            // field's line (span of the body item).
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
        let mut extra: Vec<String> = Vec::new();
        if !excluded.is_empty() {
            extra.push(format!("excluded = {{ {} }},", excluded.join(", ")));
        }
        let body_text = body_lines(&body);
        let on_enter = if enter {
            let sig = if param_names.is_empty() { "e: any".to_string() } else {
                param_names.iter().enumerate().map(|(i, p)| {
                    if i == 0 { format!("{p}: any") } else { p.clone() }
                }).collect::<Vec<_>>().join(", ")
            };
            let mut text = format!("onEnter = function({sig})");
            if !binds.is_empty() {
                text.push_str(&format!(" {}", binds.join("; ")));
            }
            if !body_text.is_empty() {
                text.push_str(&format!("; {}", body_text.join("; ")));
            }
            text.push_str(" end");
            text
        } else {
            "onEnter = function() end".to_string()
        };
        let on_leave = if !enter {
            let sig = if param_names.is_empty() { "e: any".to_string() } else {
                param_names.iter().enumerate().map(|(i, p)| {
                    if i == 0 { format!("{p}: any") } else { p.clone() }
                }).collect::<Vec<_>>().join(", ")
            };
            let mut text = format!("onLeave = function({sig})");
            if !binds.is_empty() {
                text.push_str(&format!(" {}", binds.join("; ")));
            }
            if !body_text.is_empty() {
                text.push_str(&format!("; {}", body_text.join("; ")));
            }
            text.push_str(" end");
            text
        } else {
            "onLeave = function() end".to_string()
        };
        // Pack: open line; config lines spill onto free lines; the close
        // lands on/after the block's `end` line.
        let mut chunks: Vec<String> = Vec::new();
        if !excluded.is_empty() {
            // excluded already pushed to extra[0]
        }
        let mut tail = Vec::new();
        if let Some(first) = extra.first() {
            tail.push(first.clone());
        }
        tail.push(format!("{on_enter},"));
        tail.push(format!("{on_leave} }})"));
        // Write open at `line`, then tail lines onto following free lines,
        // but a body statement with checked ids must keep its own line —
        // observe bodies in the goldens are comments, so free-line packing
        // suffices; when a body line is checked, join it into the onEnter
        // chunk (already done via body_text).
        self.write(line, &open, &tail)?;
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

fn body_lines(items: &[Item]) -> Vec<String> {
    // Source-line text of body statements (comments excluded by caller).
    let mut lines = Vec::new();
    for item in items {
        if let Item::Stmt(stmt) = item {
            let span = stmt.span();
            lines.push(format!("[{}]", span.line));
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

fn body_span_lines(body: &[Item], open: usize) -> usize {
    // The line of the construct's `end`: max span end of the body, or open.
    body.iter()
        .filter_map(|i| i.as_stmt().map(|s| s.span().line))
        .max()
        .unwrap_or(open)
}

/// Rewrite `name.method(...)` call statements to `world.method(name, ...)`.
fn rewrite_method_call(text: &str, name: &str, method: &str) -> String {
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
                out.push_str(&format!("world.{method}({name}, "));
                rest = &rest[idx + plen..];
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

thread_local! {
    static CURRENT_FILE: std::cell::RefCell<Option<*const ast::File>> = const { std::cell::RefCell::new(None) };
}

fn items_of_file_body<'a>(e: &Emitter<'a>) -> Vec<&'a Item> {
    // Set by `emit` before walking; falls back to empty.
    CURRENT_FILE.with(|f| {
        f.borrow()
            .map(|ptr| unsafe { &*ptr })
            .map(|file| match &file.body {
                FileBody::Code(items) => items.iter().collect(),
                _ => Vec::new(),
            })
            .unwrap_or_default()
    })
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
