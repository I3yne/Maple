//! Semantic analysis: SPEC §13's `MAPLE05xx` on the parsed tree (R1-M3).
//!
//! One pass builds the project context (worlds, schedule phases, component /
//! tag / struct / relation declarations, `on change` hooks); the next pass
//! walks every file in order and reports each diagnostic with its source
//! span. Every check corresponds to a row of SPEC §13; nothing is invented
//! here (F-03).

use crate::ast::*;
use crate::diagnostics::{Diagnostic, Diagnostics, Span};
use std::collections::{BTreeMap, BTreeSet};

/// One parsed file of the project, with the text its spans point into.
pub struct ProjectFile<'a> {
    /// Display path (used in diagnostics).
    pub path: &'a str,
    pub source: &'a str,
    pub file: &'a File,
}

/// Split a project text on `-- ==== FILE: <name>` markers into
/// `(name, text, file)` chunks, each parsed under its own path so file
/// kinds resolve from the chunk name (schedule files, worlds). A text
/// without markers is one chunk named after `path`. Used by
/// `maple check` (M6) and the golden analysis tests.
pub fn split_chunks(
    path: &std::path::Path,
    source: &str,
) -> Vec<(String, String, crate::ast::File)> {
    let mut owned: Vec<(String, String, crate::ast::File)> = Vec::new();
    let mut name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| {
            format!(
                "{}.mple",
                path.parent()
                    .and_then(|p| p.file_name())
                    .unwrap_or_default()
                    .to_string_lossy()
            )
        });
    let mut lines: Vec<&str> = Vec::new();
    let flush = |name: &str, lines: &[&str], owned: &mut Vec<(String, String, crate::ast::File)>| {
        if lines.is_empty() {
            return;
        }
        let text = lines.join("\n");
        let file = crate::parser::parse(std::path::Path::new(name), &text)
            .unwrap_or_else(|e| panic!("{name}: parse failed: {:?}", e.0));
        owned.push((name.to_owned(), text, file));
    };
    for line in source.split('\n') {
        if line.starts_with("-- ==== FILE:") {
            flush(name.as_str(), &lines, &mut owned);
            name = line
                .trim_start_matches("-- ==== FILE:")
                .split_whitespace()
                .next()
                .unwrap_or("file.mple")
                .to_owned();
            lines = Vec::new();
        } else {
            lines.push(line);
        }
    }
    flush(name.as_str(), &lines, &mut owned);
    owned
}

/// Run every SPEC §13 check over the project. Files are visited in the
/// given order; within a file, top to bottom — deterministic (D009's rule
/// for reporting, too).
pub fn analyze(files: &[ProjectFile<'_>]) -> Diagnostics {
    let mut ctx = Ctx::default();
    let mut schedule_diags: Vec<Vec<Diagnostic>> = vec![Vec::new(); files.len()];
    for (index, pf) in files.iter().enumerate() {
        ctx.observe(pf, &mut schedule_diags[index]);
    }

    let mut out = Vec::new();
    for (index, pf) in files.iter().enumerate() {
        out.append(&mut schedule_diags[index]);
        let mut walker = Walker {
            pf,
            ctx: &ctx,
            out: &mut out,
            state: State::root(),
        };
        walker.file();
    }
    Diagnostics(out)
}

#[derive(Default)]
struct Ctx {
    /// All declared worlds; the default one (marked `default = true`, or
    /// the first when none is marked — SPEC §2.1).
    worlds: BTreeSet<String>,
    default_world: Option<String>,
    /// phase name -> the schedule event it was declared under.
    phases: BTreeMap<String, String>,
    /// Declared components; `true` when the component carries its own
    /// struct type (`component X: SomeStruct`) — the only way a template
    /// component may be missing from a named entity (SPEC §2.3).
    components: BTreeMap<String, bool>,
    tags: BTreeSet<String>,
    /// struct name -> listed component/tag names.
    structs: BTreeMap<String, Vec<String>>,
    /// relation name -> `Some` when it carries a value type.
    relations: BTreeMap<String, bool>,
    /// Components that have an `on change` hook (MAPLE0510).
    change_hooks: BTreeSet<String>,
}

impl Ctx {
    /// Pass 1: declarations from one file. Schedule-file diagnostics are
    /// produced here because they need the whole schedule (duplicates span
    /// statements) but must be reported in file order.
    fn observe(&mut self, pf: &ProjectFile<'_>, schedule_out: &mut Vec<Diagnostic>) {
        match &pf.file.body {
            FileBody::World(decls) => {
                for (index, decl) in decls.iter().enumerate() {
                    self.worlds.insert(decl.name.clone());
                    // `default = true` wins; otherwise the first world is
                    // the default (SPEC §2.1).
                    if decl.default {
                        self.default_world = Some(decl.name.clone());
                    } else if index == 0 && self.default_world.is_none() {
                        self.default_world = Some(decl.name.clone());
                    }
                }
            }
            FileBody::Schedule(stmts) => {
                for stmt in stmts {
                    match stmt {
                        ScheduleStmt::Schedule {
                            event,
                            phases,
                            span: _,
                        } => {
                            let event_name = &event.value;
                            if matches!(
                                event_name.as_str(),
                                "Misprediction" | "RobloxGuiFocusedChanged"
                            ) {
                                schedule_out.push(Diagnostic::error(
                                    "MAPLE0507",
                                    pf.path,
                                    pf.source,
                                    event.span.clone(),
                                    format!(
                                        "`{event_name}` cannot run on a schedule (connect fails or is script-security)"
                                    ),
                                    "remove it from the schedule list",
                                ));
                            }
                            if event_name == "Rollback" {
                                schedule_out.push(
                                    Diagnostic::error(
                                        "MAPLE0515",
                                        pf.path,
                                        pf.source,
                                        event.span.clone(),
                                        "`Rollback` is scheduled but was never observed firing",
                                        "keep it only if you accept an idle phase",
                                    )
                                    .warning(),
                                );
                            }
                            for phase in phases {
                                let (name, pspan) = match phase {
                                    Phase::Name(named) => (&named.value, &named.span),
                                    Phase::Fixed { name, .. } => (&name.value, &name.span),
                                };
                                if let Some(previous) = self.phases.get(name) {
                                    schedule_out.push(Diagnostic::error(
                                        "MAPLE0506",
                                        pf.path,
                                        pf.source,
                                        pspan.clone(),
                                        format!(
                                            "phase `{name}` is already declared under `{previous}`"
                                        ),
                                        "declare a phase under exactly one event",
                                    ));
                                } else {
                                    self.phases.insert(name.clone(), event_name.clone());
                                }
                            }
                        }
                        ScheduleStmt::Startup { stems, .. } => {
                            let mut seen = BTreeSet::new();
                            for stem in stems {
                                if !seen.insert(stem.value.clone()) {
                                    schedule_out.push(Diagnostic::error(
                                        "MAPLE0513",
                                        pf.path,
                                        pf.source,
                                        stem.span.clone(),
                                        format!(
                                            "file stem `{}` is listed twice in this startup list",
                                            stem.value
                                        ),
                                        "list each file once",
                                    ));
                                }
                            }
                        }
                        ScheduleStmt::Enable { .. } => {}
                    }
                }
            }
            FileBody::Code(items) => {
                for item in items {
                    if let Item::Decl(decl) = item {
                        match &decl.kind {
                            DeclKind::Component { name, body } => {
                                let own_struct = matches!(body, TypeBody::Named(_));
                                self.components.insert(name.value.clone(), own_struct);
                            }
                            DeclKind::Tag { name } => {
                                self.tags.insert(name.value.clone());
                            }
                            DeclKind::Struct { name, fields, .. } => {
                                self.structs.insert(
                                    name.value.clone(),
                                    fields.iter().map(|f| f.value.clone()).collect(),
                                );
                            }
                            DeclKind::Relation { name, ty } => {
                                self.relations.insert(name.value.clone(), ty.is_some());
                            }
                            _ => {}
                        }
                    }
                    // `on change X` hooks anywhere (MAPLE0510).
                    if let Item::Stmt(Stmt::On {
                        head: HookHead::Component { verb, component, .. },
                        ..
                    }) = item
                    {
                        if verb.value == "change" {
                            self.change_hooks.insert(component.value.clone());
                        }
                    }
                }
            }
        }
    }
}

struct State {
    /// Bindings of the innermost query context (loop or observe), in name
    /// order: index 0 is the entity variable.
    bindings: Vec<(String, Binding)>,
    /// Inside `for ... in query` — the MAPLE0511 context.
    in_query_loop: bool,
}

impl State {
    fn root() -> Self {
        Self {
            bindings: Vec::new(),
            in_query_loop: false,
        }
    }
}

#[derive(Clone, Debug)]
struct Binding {
    /// The component/tag/relation the binding reads, when it is one.
    component: Option<String>,
    /// The term was read-only (`-T` / `read` / `const`).
    readonly: bool,
    /// The component's value type can be determined from its declaration.
    type_known: bool,
}

struct Walker<'a, 'f> {
    pf: &'f ProjectFile<'a>,
    ctx: &'f Ctx,
    out: &'f mut Vec<Diagnostic>,
    state: State,
}

impl<'a, 'f> Walker<'a, 'f> {
    fn error(&mut self, code: &'static str, span: Span, message: String, fix: &str) {
        self.out.push(Diagnostic::error(
            code,
            self.pf.path,
            self.pf.source,
            span,
            message,
            fix,
        ));
    }

    fn warn(&mut self, code: &'static str, span: Span, message: String, fix: &str) {
        self.out.push(
            Diagnostic::error(
                code,
                self.pf.path,
                self.pf.source,
                span,
                message,
                fix,
            )
            .warning(),
        );
    }

    fn file(&mut self) {
        // MAPLE0508: no side marker on @world / @schedule files (D025).
        if let Some(marker) = &self.pf.file.side {
            if !matches!(self.pf.file.body, FileBody::Code(_)) {
                self.error(
                    "MAPLE0508",
                    marker.span.clone(),
                    "a side marker is not allowed on an @world or @schedule file".to_owned(),
                    "delete the side marker",
                );
            }
        }
        match &self.pf.file.body {
            FileBody::World(_) | FileBody::Schedule(_) => {}
            FileBody::Code(items) => self.items(items),
        }
    }

    fn items(&mut self, items: &[Item]) {
        for item in items {
            self.item(item);
        }
    }

    fn item(&mut self, item: &Item) {
        if let Item::Decl(decl) = item {
            self.decl(decl);
            return;
        }
        let stmt = match item {
            Item::Stmt(stmt) => stmt,
            Item::Decl(_) => unreachable!(),
        };
        self.stmt(stmt);
    }

    fn decl(&mut self, decl: &Decl) {
        self.attributes(&decl.attributes, &decl.kind);
        match &decl.kind {
            DeclKind::Component { .. }
            | DeclKind::Tag { .. }
            | DeclKind::Resource { .. }
            | DeclKind::Struct { .. }
            | DeclKind::Relation { .. }
            | DeclKind::Event { .. }
            | DeclKind::Signal { .. }
            | DeclKind::Query { .. }
            | DeclKind::Service { .. } => {}
        }
    }

    /// MAPLE0505 (side marker misplaced/duplicated) and MAPLE0514
    /// (annotation on the wrong kind of target).
    fn attributes(&mut self, attributes: &[Attribute], kind: &DeclKind) {
        for attribute in attributes {
            let name = &attribute.name.value;
            if matches!(name.as_str(), "server" | "client" | "shared") {
                self.error(
                    "MAPLE0505",
                    attribute.span.clone(),
                    format!(
                        "side marker `@{name}` is not on the first line of the file (or is a duplicate)"
                    ),
                    "keep at most one side marker, on its own line above the first declaration",
                );
                continue;
            }
            let (valid, target) = match name.as_str() {
                "replicated" | "linked" => (
                    matches!(kind, DeclKind::Component { .. }),
                    "a component",
                ),
                "collection" => (matches!(kind, DeclKind::Tag { .. }), "a tag"),
                "remote" => (matches!(kind, DeclKind::Event { .. }), "an event"),
                _ => (true, ""),
            };
            if !valid {
                self.error(
                    "MAPLE0514",
                    attribute.span.clone(),
                    format!("`@{name}` may only be applied to {target}"),
                    &format!("apply `@{name}` to {target}, or delete it"),
                );
            }
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Entity {
                name,
                worlds,
                body,
                span,
            } => {
                self.entity(name, worlds, None, body, span);
            }
            Stmt::Emit {
                body, audience, except, ..
            } => {
                self.body_items(body);
                if let Some(list) = audience {
                    for expr in list {
                        self.expr(expr);
                    }
                }
                if let Some(list) = except {
                    for expr in list {
                        self.expr(expr);
                    }
                }
            }
            Stmt::On {
                head,
                params,
                body,
                span,
            } => {
                self.hook_head(head, params, span);
                // A handler body is a fresh scope: no loop bindings apply.
                let saved = std::mem::replace(&mut self.state, State::root());
                self.items(body);
                self.state = saved;
            }
            Stmt::Observe {
                enter: _,
                query,
                params,
                body,
                span,
            } => {
                let saved = std::mem::replace(
                    &mut self.state,
                    State {
                        bindings: bind_names(params, query, self.ctx),
                        in_query_loop: false,
                    },
                );
                self.items(body);
                self.state = saved;
                let _ = span;
            }
            Stmt::Enable { .. } | Stmt::Break { .. } | Stmt::Continue { .. } => {}
            Stmt::Local {
                name,
                ty,
                value,
                func,
                span,
            } => {
                // `local e: Slime = entity { ... }` checks against the
                // struct (SPEC §2.3, D008).
                if let (Some(ty), Some(Expr::Entity {
                    name: entity_name,
                    worlds,
                    body,
                    span: entity_span,
                })) = (ty, value)
                {
                    self.entity(entity_name, worlds, Some(ty), body, entity_span);
                } else if let Some(value) = value {
                    self.expr(value);
                }
                if let Some(func) = func {
                    let saved = std::mem::replace(&mut self.state, State::root());
                    self.items(&func.body);
                    self.state = saved;
                }
                let _ = (name, span);
            }
            Stmt::Function { func, .. } => {
                let saved = std::mem::replace(&mut self.state, State::root());
                self.items(&func.body);
                self.state = saved;
            }
            // Nested blocks stay in the same scope: a query loop's bindings
            // (and the loop context) remain visible inside `if`/`while`/...
            Stmt::If {
                arms,
                otherwise,
                ..
            } => {
                for (cond, body) in arms {
                    self.expr(cond);
                    self.items(body);
                }
                if let Some(body) = otherwise {
                    self.items(body);
                }
            }
            Stmt::While { cond, body, .. } => {
                self.expr(cond);
                self.items(body);
            }
            Stmt::Repeat { body, cond, .. } => {
                self.items(body);
                self.expr(cond);
            }
            Stmt::Do { body, .. } => self.items(body),
            Stmt::ForIn {
                names,
                iter,
                body,
                ..
            } => {
                if let Iterator::Query { world, terms, .. } = iter {
                    self.query_world(world);
                    let saved = std::mem::replace(
                        &mut self.state,
                        State {
                            bindings: bind_names_raw(names, terms, self.ctx),
                            in_query_loop: true,
                        },
                    );
                    self.items(body);
                    self.state = saved;
                } else {
                    if let Iterator::Expr(expr) = iter {
                        self.expr(expr);
                    }
                    // Still the same scope (a nested plain `for` inside a
                    // query loop keeps the outer bindings and context).
                    self.items(body);
                }
            }
            Stmt::ForNum {
                start,
                stop,
                step,
                body,
                ..
            } => {
                self.expr(start);
                self.expr(stop);
                if let Some(step) = step {
                    self.expr(step);
                }
                self.items(body);
            }
            Stmt::Return { values, .. } => {
                for value in values {
                    self.expr(value);
                }
            }
            Stmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                self.expr(value);
                self.assignment(target, *op, span);
            }
            Stmt::Expr { expr, .. } => self.expr(expr),
        }
    }

    /// MAPLE0501 / MAPLE0502 for `on <Phase>` and MAPLE0512 for
    /// `on change` arity.
    fn hook_head(&mut self, head: &HookHead, params: &[Param], on_span: &Span) {
        match head {
            HookHead::Phase { phase, span } => {
                if matches!(phase.value.as_str(), "Misprediction" | "RobloxGuiFocusedChanged") {
                    self.error(
                        "MAPLE0502",
                        span.clone(),
                        format!("`{}` cannot be connected from game code", phase.value),
                        "handle a usable event instead",
                    );
                    return;
                }
                if let Some(event) = self.ctx.phases.get(&phase.value) {
                    let server_side = matches!(
                        self.pf.file.side,
                        Some(SideMarker {
                            side: Side::Server,
                            ..
                        })
                    );
                    if server_side && matches!(event.as_str(), "PreRender" | "RenderStepped") {
                        self.error(
                            "MAPLE0502",
                            span.clone(),
                            format!(
                                "`{event}` is client-only; this handler file is `@server`"
                            ),
                            "move the handler to a client or shared file",
                        );
                    }
                } else if !matches!(
                    phase.value.as_str(),
                    "PreStartup" | "Startup" | "PostStartup" | "Ready"
                ) {
                    self.error(
                        "MAPLE0501",
                        span.clone(),
                        format!(
                            "phase `{}` is not declared in the schedule file",
                            phase.value
                        ),
                        "declare the phase with `schedule <Event> { ... }`, or use a declared one",
                    );
                }
            }
            HookHead::Component { verb, component, .. } => {
                if verb.value == "change" {
                    let ok = params.len() == 2
                        && params[0].name.value == "e"
                        && params[1].name.value == "new";
                    if !ok {
                        self.error(
                            "MAPLE0512",
                            on_span.clone(),
                            "`on change` handlers must take exactly `(e, new)`".to_owned(),
                            "write the handler as `on change Component(e, new)`",
                        );
                    }
                }
                let _ = component;
            }
            HookHead::Lifecycle { .. } | HookHead::PhaseState { .. } => {}
        }
    }

    /// The `entity` statement/expression: MAPLE0509 (worlds) and MAPLE0503
    /// (struct template, SPEC §2.3 / O-01 / D008).
    fn entity(
        &mut self,
        name: &Option<Spanned<String>>,
        worlds: &[Spanned<String>],
        annotation: Option<&Type>,
        body: &[BodyItem],
        span: &Span,
    ) {
        for world in worlds {
            self.world_use(&world.value, &world.span);
        }
        // Which struct applies: the explicit annotation, else the name with
        // the first letter's case ignored.
        let struct_name = annotation.and_then(|ty| match ty {
            Type::Named { path, .. } if path.len() == 1 => Some(path[0].value.clone()),
            _ => None,
        }).or_else(|| {
            let entity_name = name.as_ref()?.value.clone();
            self.ctx.structs.keys().find(|struct_name| {
                same_first_letter_case_insensitive(&entity_name, struct_name)
            }).cloned()
        });
        if let Some(struct_name) = struct_name {
            if let Some(template) = self.ctx.structs.get(&struct_name) {
                for wanted in template {
                    let provided = body.iter().any(|item| match &item.kind {
                        BodyItemKind::Assign { name, .. }
                        | BodyItemKind::Bare { name }
                        | BodyItemKind::RelationCall { name, .. }
                        | BodyItemKind::RelationAssign { name, .. }
                        | BodyItemKind::TypedField { name, .. } => &name.value == wanted,
                    });
                    if provided {
                        continue;
                    }
                    // Missing is allowed only when the component carries
                    // its own struct type.
                    let carries = self
                        .ctx
                        .components
                        .get(wanted)
                        .copied()
                        .unwrap_or(false);
                    if !carries {
                        self.error(
                            "MAPLE0503",
                            span.clone(),
                            format!(
                                "entity does not provide `{wanted}` required by struct `{struct_name}`"
                            ),
                            "add the component to the entity body, or give the component its own struct",
                        );
                    }
                }
            }
        }
        self.body_items(body);
    }

    fn world_use(&mut self, world: &str, span: &Span) {
        let declared = self.ctx.worlds.contains(world);
        let is_default = self.ctx.default_world.as_deref() == Some(world);
        if declared && !is_default {
            self.error(
                "MAPLE0509",
                span.clone(),
                format!(
                    "world `{world}` is not the default world; multi-world use is deferred (D020)"
                ),
                "use the default world until multi-world support lands",
            );
        } else if !declared {
            // No such world declared: not the default either (SPEC §2.1 —
            // only declared worlds exist, and only one is default).
            self.error(
                "MAPLE0509",
                span.clone(),
                format!("world `{world}` is not declared, and multi-world use is deferred (D020)"),
                "use the default world until multi-world support lands",
            );
        }
    }

    fn query_world(&mut self, world: &Option<Spanned<String>>) {
        if let Some(world) = world {
            self.world_use(&world.value, &world.span);
        }
    }

    fn body_items(&mut self, items: &[BodyItem]) {
        for item in items {
            if let BodyItemKind::Assign { value, .. } = &item.kind {
                self.expr(value);
            }
            if let BodyItemKind::RelationAssign { value, .. } = &item.kind {
                self.expr(value);
            }
        }
    }

    fn expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Lit { .. } => {}
            Expr::Index { base, key, .. } => {
                self.expr(base);
                self.expr(key);
            }
            Expr::Call { callee, args, .. } => {
                // MAPLE0509: a call through a declared non-default world
                // (`Lobby.emit(...)`, `Lobby.get(...)`).
                if let Expr::Index { base, .. } = callee.as_ref() {
                    if let Expr::Lit { text, span } = base.as_ref() {
                        if self.ctx.worlds.contains(text)
                            && self.ctx.default_world.as_deref() != Some(text.as_str())
                        {
                            self.error(
                                "MAPLE0509",
                                span.clone(),
                                format!(
                                    "world `{text}` is not the default world; multi-world use is deferred (D020)"
                                ),
                                "use the default world until multi-world support lands",
                            );
                        }
                    }
                }
                self.expr(callee);
                for arg in args {
                    self.expr(arg);
                }
            }
            Expr::Binary { lhs, rhs, .. } => {
                self.expr(lhs);
                self.expr(rhs);
            }
            Expr::Unary { operand, .. } => self.expr(operand),
            Expr::Table { entries, .. } => {
                for entry in entries {
                    match entry {
                        TableEntry::Pair { key, value } => {
                            self.expr(key);
                            self.expr(value);
                        }
                        TableEntry::Value(value) => self.expr(value),
                    }
                }
            }
            Expr::Func { func, .. } => {
                let saved = std::mem::replace(&mut self.state, State::root());
                self.items(&func.body);
                self.state = saved;
            }
            Expr::Paren { inner, .. } => self.expr(inner),
            Expr::Entity {
                name,
                worlds,
                body,
                span,
            } => self.entity(name, worlds, None, body, span),
            Expr::Query { world, terms, .. } => {
                self.query_world(world);
                for term in terms {
                    if let Some(RelationArg::Expr(arg)) = &term.arg {
                        self.expr(arg);
                    }
                }
            }
        }
    }

    /// MAPLE0504 (read-only / unknown-type write), MAPLE0510 (in-place
    /// mutation with an `on change` hook), MAPLE0511 (mutating another
    /// entity inside a query loop).
    fn assignment(&mut self, target: &Expr, _op: AssignOp, span: &Span) {
        match target {
            Expr::Lit { text, span: target_span } => {
                let found = self
                    .state
                    .bindings
                    .iter()
                    .find(|(name, _)| name == text)
                    .map(|(_, binding)| binding.clone());
                if let Some(binding) = found {
                    self.write_checks(&binding, target_span, span, text, false);
                }
            }
            Expr::Index { base, span: index_span, .. } => {
                let base_name = match base.as_ref() {
                    Expr::Lit { text, .. } => Some(text.clone()),
                    _ => None,
                };
                let binding = base_name.as_ref().and_then(|name| {
                    self.state
                        .bindings
                        .iter()
                        .find(|(binding_name, _)| binding_name == name)
                        .map(|(_, binding)| binding.clone())
                });
                match binding {
                    Some(binding) => {
                        // Field write on a binding.
                        if binding.readonly {
                            let name = base_name.unwrap_or_default();
                            self.write_checks(&binding, index_span, span, &name, true);
                            return;
                        }
                        if let Some(component) = &binding.component {
                            if self.ctx.change_hooks.contains(component) {
                                self.warn(
                                    "MAPLE0510",
                                    span.clone(),
                                    format!(
                                        "in-place field write to `{component}` while an `on change {component}` hook exists; the hook fires only on `set`"
                                    ),
                                    "reassign through `e.set(...)`, or drop the hook",
                                );
                            }
                        }
                        // Current entity inside its own loop: safe (C12).
                    }
                    None => {
                        if self.state.in_query_loop {
                            self.warn(
                                "MAPLE0511",
                                span.clone(),
                                "mutation of an entity that is not the loop's own inside a query loop (unsafe, no deferral in jecs; Q12)"
                                    .to_owned(),
                                "buffer the change and apply it after the loop",
                            );
                        }
                    }
                }
                let _ = index_span;
            }
            _ => {}
        }
    }

    /// The write itself: MAPLE0504 when the binding is read-only or its
    /// component type cannot be determined.
    fn write_checks(
        &mut self,
        binding: &Binding,
        target_span: &Span,
        span: &Span,
        name: &str,
        field: bool,
    ) {
        if binding.readonly {
            self.error(
                "MAPLE0504",
                target_span.clone(),
                format!(
                    "`{name}` binds a read-only term; writing back {} is an error",
                    if field { "a field of it" } else { "it" }
                ),
                "write the component with `e.set(...)`",
            );
            return;
        }
        if !binding.type_known {
            self.error(
                "MAPLE0504",
                target_span.clone(),
                format!(
                    "the component type of `{name}` cannot be determined, so this assignment cannot be rewritten"
                ),
                "declare the component, or write the component with `e.set(...)`",
            );
        }
        let _ = span;
    }
}

/// `slime` ↔ `Slime`: same name ignoring the first letter's case
/// (SPEC §2.3, O-01).
fn same_first_letter_case_insensitive(a: &str, b: &str) -> bool {
    let (a_bytes, b_bytes) = (a.as_bytes(), b.as_bytes());
    if a_bytes.len() != b_bytes.len() || a_bytes.is_empty() {
        return false;
    }
    // The first letter's case is ignored; the rest must match exactly
    // (`slime` <-> `Slime`, but `SLIME` does not match `Slime`).
    a_bytes[0].is_ascii_alphabetic()
        && a_bytes[0].eq_ignore_ascii_case(&b_bytes[0])
        && a[1..] == b[1..]
}

/// The D035/SPEC §4.4 alignment: name 0 is the entity; the remaining names
/// take the data-carrying terms in written order (tags, `with`/`without`
/// terms and given-target pairs bind nothing, so no name is consumed).
fn bind_names(params: &[Param], terms: &[Term], ctx: &Ctx) -> Vec<(String, Binding)> {
    let names: Vec<Spanned<String>> = params
        .iter()
        .map(|param| param.name.clone())
        .collect();
    bind_names_raw(&names, terms, ctx)
}

fn bind_names_raw(
    names: &[Spanned<String>],
    terms: &[Term],
    ctx: &Ctx,
) -> Vec<(String, Binding)> {
    let mut bound: Vec<(String, Binding)> = Vec::new();
    if let Some(entity) = names.first() {
        bound.push((
            entity.value.clone(),
            Binding {
                component: None,
                readonly: false,
                type_known: true,
            },
        ));
    }
    let mut data_terms = terms.iter().filter_map(|term| term_binding(term, ctx));
    for name in names.iter().skip(1) {
        let binding = data_terms.next().unwrap_or(Binding {
            component: None,
            readonly: false,
            type_known: false,
        });
        bound.push((name.value.clone(), binding));
    }
    bound
}

fn term_binding(term: &Term, ctx: &Ctx) -> Option<Binding> {
    if matches!(
        term.prefix,
        Some(TermPrefix::Without) | Some(TermPrefix::With)
    ) {
        return None;
    }
    if let Some(arg) = &term.arg {
        return match arg {
            RelationArg::Wildcard(_) => {
                // Valued relation -> its value type; unvalued -> the target
                // (an EntityId); undeclared -> unknown (D035).
                let declared = ctx.relations.get(&term.name.value);
                Some(Binding {
                    component: Some(term.name.value.clone()),
                    readonly: false,
                    type_known: declared.is_some(),
                })
            }
            RelationArg::Expr(_) => None, // given target binds nothing
        };
    }
    let name = &term.name.value;
    if ctx.tags.contains(name) {
        return None;
    }
    if !ctx.components.contains_key(name) && !ctx.relations.contains_key(name) {
        // Not a declared component: the value type cannot be determined.
        return Some(Binding {
            component: Some(name.clone()),
            readonly: matches!(term.prefix, Some(TermPrefix::ReadOnly)),
            type_known: false,
        });
    }
    Some(Binding {
        component: Some(name.clone()),
        readonly: matches!(term.prefix, Some(TermPrefix::ReadOnly)),
        type_known: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser;

    /// Parse a multi-file fixture (`-- ==== FILE: name.mple ====` markers,
    /// the Round 0 golden format) and analyze it.
    fn analyze_fixture(source: &str) -> Vec<Diagnostic> {
        use std::path::Path;
        let mut files = Vec::new();
        let mut owned: Vec<(String, String, File)> = Vec::new();
        let mut name = String::from("single.mple");
        let mut lines: Vec<&str> = Vec::new();
        let mut flush = |name: &str, lines: &[&str], owned: &mut Vec<(String, String, File)>| {
            if lines.is_empty() {
                return;
            }
            let text = lines.join("\n");
            let file = parser::parse(Path::new(name), &text).expect(name);
            owned.push((name.to_owned(), text, file));
        };
        for line in source.split('\n') {
            if line.starts_with("-- ==== FILE:") {
                flush(&name, &lines, &mut owned);
                name = line
                    .trim_start_matches("-- ==== FILE:")
                    .split_whitespace()
                    .next()
                    .unwrap_or("file.mple")
                    .to_owned();
                lines = Vec::new();
            } else {
                lines.push(line);
            }
        }
        flush(&name, &lines, &mut owned);
        for (name, text, file) in &owned {
            files.push(ProjectFile {
                path: name,
                source: text,
                file,
            });
        }
        analyze(&files).0
    }

    fn codes(source: &str) -> Vec<String> {
        analyze_fixture(source)
            .iter()
            .map(|d| d.code.to_owned())
            .collect()
    }

    fn assert_single(source: &str, code: &str) -> Diagnostic {
        let found = codes(source);
        assert_eq!(found, vec![code.to_owned()], "codes for:\n{source}");
        analyze_fixture(source).into_iter().next().unwrap()
    }

    #[test]
    fn clean_project_reports_nothing() {
        let source = "-- ==== FILE: world.mple ====\n@world\nworld Main { default = true }\n-- ==== FILE: schedule.mple ====\n@schedule\nschedule Heartbeat {\n\tUpdate\n}\n-- ==== FILE: main.mple ====\ncomponent Health: number\non Update(dt)\n\tfor e, hp in query { Health } do\n\t\thp -= 1\n\tend\nend\n";
        assert!(codes(source).is_empty(), "{:?}", codes(source));
    }

    #[test]
    fn map_0501_undeclared_phase() {
        // Lines are chunk-relative: `on Warp` is line 1 of main.mple.
        let d = assert_single(
            "-- ==== FILE: schedule.mple ====\n@schedule\nschedule Heartbeat {\n\tUpdate\n}\n-- ==== FILE: main.mple ====\non Warp(dt)\nend\n",
            "MAPLE0501",
        );
        assert_eq!(d.span.line, 1, "{d:?}");
    }

    #[test]
    fn map_0502_client_only_event_on_server_file() {
        let d = assert_single(
            "-- ==== FILE: schedule.mple ====\n@schedule\nschedule RenderStepped {\n\tCamera\n}\n-- ==== FILE: main.mple ====\n@server\non Camera()\nend\n",
            "MAPLE0502",
        );
        assert_eq!(d.span.line, 2, "{d:?}");
    }

    #[test]
    fn map_0502_unusable_event_handler() {
        assert_single("on Misprediction()\nend\n", "MAPLE0502");
    }

    #[test]
    fn map_0503_struct_mismatch() {
        let d = assert_single(
            "struct Slime {\n\tPosition\n\tHealth\n}\nentity slime {\n\tPosition\n}\n",
            "MAPLE0503",
        );
        assert_eq!(d.span.line, 5, "{d:?}");
    }

    #[test]
    fn map_0503_extra_components_and_own_struct_are_allowed() {
        let source = "struct Slime {\n\tPosition\n\tHealth\n}\ncomponent Health: Slime2\nentity slime {\n\tPosition\n\tVelocity\n}\n";
        assert!(codes(source).is_empty(), "{:?}", codes(source));
    }

    #[test]
    fn map_0504_read_only_write() {
        let d = assert_single(
            "component Velocity: number\nfor e, vel in query { -Velocity } do\n\tvel = 1\nend\n",
            "MAPLE0504",
        );
        assert_eq!(d.span.line, 3, "{d:?}");
    }

    #[test]
    fn map_0504_unknown_component_type() {
        assert_single(
            "for e, hp in query { Health } do\n\thp = 1\nend\n",
            "MAPLE0504",
        );
    }

    #[test]
    fn map_0505_side_marker_misplaced() {
        assert_single(
            "component Health: number\n@server\nstruct S {\n}\n",
            "MAPLE0505",
        );
    }

    #[test]
    fn map_0506_phase_under_two_events() {
        assert_single(
            "-- ==== FILE: schedule.mple ====\n@schedule\nschedule Heartbeat {\n\tUpdate\n}\nschedule Stepped {\n\tUpdate\n}\n",
            "MAPLE0506",
        );
    }

    #[test]
    fn map_0507_unschedulable_event() {
        let d = assert_single(
            "@schedule\nschedule Misprediction {\n\tUpdate\n}\n",
            "MAPLE0507",
        );
        assert_eq!(d.span.line, 2, "{d:?}");
    }

    #[test]
    fn map_0508_side_marker_on_schedule_file() {
        assert_single("@server\n@schedule\nschedule Heartbeat {\n\tUpdate\n}\n", "MAPLE0508");
    }

    #[test]
    fn map_0509_non_default_world_use() {
        let d = assert_single(
            "@world\nworld Main { default = true }\nworld Lobby\n-- ==== FILE: main.mple ====\nentity shopkeeper in Lobby {\n}\n",
            "MAPLE0509",
        );
        assert_eq!(d.span.line, 1, "{d:?}");
    }

    #[test]
    fn map_0509_world_qualified_call() {
        assert_single(
            "@world\nworld Main { default = true }\nworld Lobby\n-- ==== FILE: main.mple ====\nlocal x = Lobby.get(GameClock)\n",
            "MAPLE0509",
        );
    }

    #[test]
    fn map_0510_in_place_mutation_with_change_hook() {
        let d = assert_single(
            "component Position { x: number }\non change Position(e, new)\nend\nfor e, pos in query { Position } do\n\tpos.x += 1\nend\n",
            "MAPLE0510",
        );
        assert_eq!(d.span.line, 5, "{d:?}");
    }

    #[test]
    fn map_0511_mutation_of_another_entity_in_loop() {
        let d = assert_single(
            "component Health: number\nfor e, hp in query { Health } do\n\tother.hp = 0\nend\n",
            "MAPLE0511",
        );
        assert_eq!(d.span.line, 3, "{d:?}");
    }

    #[test]
    fn map_0512_change_arity() {
        let d = assert_single(
            "component Health: number\non change Health(e, old, new)\nend\n",
            "MAPLE0512",
        );
        assert_eq!(d.span.line, 2, "{d:?}");
    }

    #[test]
    fn map_0513_duplicate_startup_stem() {
        assert_single(
            "@schedule\nPreStartup {\n\tsystem_a\n\tsystem_b\n\tsystem_a\n}\n",
            "MAPLE0513",
        );
    }

    #[test]
    fn map_0514_annotation_on_wrong_target() {
        let d = assert_single("@collection tag Enemy\n@collection component Nope: number\n", "MAPLE0514");
        assert_eq!(d.span.line, 2, "{d:?}");
    }

    #[test]
    fn map_0515_rollback_warning() {
        // Rollback is a RunService *event* (C16): scheduling it warns.
        let diags = analyze_fixture("@schedule\nschedule Rollback {\n\tUpdate\n}\n");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "MAPLE0515");
        assert_eq!(diags[0].severity, crate::diagnostics::Severity::Warning);
    }

    #[test]
    fn startup_builtin_phases_are_not_0501() {
        let source = "on PreStartup() end\non Ready() end\n";
        assert!(codes(source).is_empty(), "{:?}", codes(source));
    }
}
