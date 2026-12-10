//! The Maple syntax tree (SPEC §16). Every node carries a [`Span`].
//!
//! The tree is lossless enough for the emitter to work from source plus
//! spans (CODEGEN_NOTES.md): expression and type nodes keep the byte range
//! of their source text, so Luau that Maple does not rewrite is re-printed
//! from the original file (O-12 line correspondence).

use crate::diagnostics::Span;

#[derive(Clone, Debug)]
pub struct File {
    /// `@server` / `@client` / `@shared` on the first non-comment line (D025).
    pub side: Option<SideMarker>,
    pub body: FileBody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Server,
    Client,
    Shared,
}

#[derive(Clone, Debug)]
pub struct SideMarker {
    pub side: Side,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum FileBody {
    /// `@world` file: only `world` declarations may follow.
    World(Vec<WorldDecl>),
    /// `@schedule` file: only schedule statements may follow.
    Schedule(Vec<ScheduleStmt>),
    /// An ordinary code file.
    Code(Vec<Item>),
}

#[derive(Clone, Debug)]
pub struct WorldDecl {
    pub name: String,
    pub default: bool,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum ScheduleStmt {
    /// `schedule Heartbeat { Input Update FixedUpdate { dt = 1/60 } }`
    Schedule {
        event: Spanned<String>,
        phases: Vec<Phase>,
        span: Span,
    },
    /// `PreStartup { file_name file2_name }`
    Startup {
        phase: String,
        stems: Vec<Spanned<String>>,
        span: Span,
    },
    /// `enable Input` / `disable Input` (also valid in code files).
    Enable {
        enable: bool,
        name: Spanned<String>,
        span: Span,
    },
}

#[derive(Clone, Debug)]
pub enum Phase {
    Name(Spanned<String>),
    /// `FixedUpdate { dt = 1/60 }` — fixed timestep.
    Fixed {
        name: Spanned<String>,
        /// The `dt` value expression, kept as source text for the emitter.
        dt: Expr,
        span: Span,
    },
}

/// One item of a code file: a declaration or a statement.
#[derive(Clone, Debug)]
pub enum Item {
    Decl(Decl),
    Stmt(Stmt),
}

impl Item {
    /// The attributes prefixed to this item (declarations only).
    pub fn attributes(&self) -> &[Attribute] {
        match self {
            Item::Decl(decl) => &decl.attributes,
            Item::Stmt(_) => &[],
        }
    }

    /// The statement, if this item is one.
    pub fn as_stmt(&self) -> Option<&Stmt> {
        match self {
            Item::Stmt(stmt) => Some(stmt),
            Item::Decl(_) => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: Spanned<String>,
    /// `@name(arg, ...)` — direction (`client -> server`), barewords, strings.
    pub args: Vec<AttrArg>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum AttrArg {
    Ident(Spanned<String>),
    Str(Spanned<String>),
    /// `client -> server`
    Direction {
        from: Spanned<String>,
        to: Spanned<String>,
        span: Span,
    },
    Number(Spanned<String>),
}

#[derive(Clone, Debug)]
pub struct Decl {
    pub attributes: Vec<Attribute>,
    pub kind: DeclKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum DeclKind {
    /// `component Name { ... }` / `component Name: TypeName`
    Component {
        name: Spanned<String>,
        body: TypeBody,
    },
    /// `tag Name`
    Tag { name: Spanned<String> },
    /// `resource Name { ... }` / `resource Name: TypeName`
    Resource {
        name: Spanned<String>,
        body: TypeBody,
    },
    /// `struct Name { bare names }`
    Struct {
        name: Spanned<String>,
        fields: Vec<Spanned<String>>,
        span: Span,
    },
    /// `relation Name [: TypeName]`
    Relation {
        name: Spanned<String>,
        ty: Option<Type>,
    },
    /// `event Name { fields }` / `event Name { single: Type }`
    Event {
        name: Spanned<String>,
        fields: Vec<BodyItem>,
        span: Span,
    },
    /// `signal Name(params)`
    Signal {
        name: Spanned<String>,
        params: Vec<Param>,
        span: Span,
    },
    /// `query Name { terms }` (declaration form; `@cached` is an attribute)
    Query {
        name: Option<Spanned<String>>,
        body: Vec<Term>,
        span: Span,
    },
    /// `service Players ReplicatedStorage` / `service { ... }`
    Service {
        names: Vec<Spanned<String>>,
        span: Span,
    },
}

/// A component/resource body: either a typed field list or a named type.
#[derive(Clone, Debug)]
pub enum TypeBody {
    /// `component Health: number`
    Named(Type),
    /// `component Position { x: number, y: number }` — parsed with the
    /// same body items as entity bodies (typed fields, assignments, ...).
    Fields(Vec<BodyItem>),
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: Spanned<String>,
    pub ty: Option<Type>,
    /// Field initialiser (`x = 1`), kept as an expression for the emitter.
    pub value: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: Spanned<String>,
    pub ty: Option<Type>,
}

/// A type, parsed as source and kept as a tree where the shape matters.
#[derive(Clone, Debug)]
pub enum Type {
    /// `number`, `EntityId`, `Vector3`, `Model`, `Foo.Bar`
    Named { path: Vec<Spanned<String>>, span: Span },
    /// `{ string }` — array type; `{ x: number }` — table type.
    Table { fields: Vec<Field>, array: bool, span: Span },
}

impl Type {
    pub fn span(&self) -> &Span {
        match self {
            Type::Named { span, .. } | Type::Table { span, .. } => span,
        }
    }
}

/// One query term: optional prefix + identifier [+ relation argument].
#[derive(Clone, Debug)]
pub struct Term {
    pub prefix: Option<TermPrefix>,
    /// The component/tag/relation name (or `_` wildcard inside a relation call).
    pub name: Spanned<String>,
    /// `ChildOf(player)` — the relation's argument, in relation terms.
    pub arg: Option<RelationArg>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermPrefix {
    /// `-` / `read` / `const`
    ReadOnly,
    /// `!` / `without`
    Without,
    /// `&` / `with`
    With,
    /// `?`
    Optional,
    /// `+`
    Required,
}

#[derive(Clone, Debug)]
pub enum RelationArg {
    /// `ChildOf(player)` — an expression argument.
    Expr(Expr),
    /// `Targeting(_)` — the wildcard target.
    Wildcard(Span),
}

#[derive(Clone, Debug)]
pub enum Stmt {
    /// `entity [Name] [in WorldList] { ... }`
    Entity {
        name: Option<Spanned<String>>,
        worlds: Vec<Spanned<String>>,
        body: Vec<BodyItem>,
        span: Span,
    },
    /// `emit Event { ... } [to L] [except L]`
    Emit {
        event: Spanned<String>,
        body: Vec<BodyItem>,
        audience: Option<Vec<Expr>>,
        except: Option<Vec<Expr>>,
        span: Span,
    },
    /// `on <HookHead>(params) ... end`
    On {
        head: HookHead,
        params: Vec<Param>,
        body: Vec<Item>,
        span: Span,
    },
    /// `observe enter|leave { terms }(params) ... end`
    Observe {
        enter: bool,
        query: Vec<Term>,
        params: Vec<Param>,
        body: Vec<Item>,
        span: Span,
    },
    /// `enable Name` / `disable Name`
    Enable {
        enable: bool,
        name: Spanned<String>,
        span: Span,
    },
    /// `local [function Name(params) ... end |] [Name [: Type] = Expr]`
    Local {
        name: Spanned<String>,
        ty: Option<Type>,
        value: Option<Expr>,
        /// `local function f(...) ... end`
        func: Option<FuncBody>,
        span: Span,
    },
    /// `function Name(params) ... end` (statement form)
    Function {
        name: Expr,
        func: FuncBody,
        span: Span,
    },
    /// `if Expr then Block [elseif ...] [else Block] end`
    If {
        arms: Vec<(Expr, Vec<Item>)>,
        otherwise: Option<Vec<Item>>,
        span: Span,
    },
    /// `while Expr do Block end`
    While {
        cond: Expr,
        body: Vec<Item>,
        span: Span,
    },
    /// `repeat Block until Expr`
    Repeat {
        body: Vec<Item>,
        cond: Expr,
        span: Span,
    },
    /// `for a, b in <iterator> do Block end` (query/events/general iterators)
    ForIn {
        names: Vec<Spanned<String>>,
        iter: Iterator,
        body: Vec<Item>,
        span: Span,
    },
    /// `for i = 1, 10 [, step] do Block end`
    ForNum {
        name: Spanned<String>,
        start: Expr,
        stop: Expr,
        step: Option<Expr>,
        body: Vec<Item>,
        span: Span,
    },
    Return {
        values: Vec<Expr>,
        span: Span,
    },
    Break {
        span: Span,
    },
    Continue {
        span: Span,
    },
    /// `target = expr`, `target op= expr` (including Maple's `+=` / `-=`)
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    /// Any other expression used as a statement (`net.allow(...)`, calls).
    Expr {
        expr: Expr,
        span: Span,
    },
    /// `do Block end`
    Do {
        body: Vec<Item>,
        span: Span,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Mod,
}

#[derive(Clone, Debug)]
pub enum HookHead {
    /// `on add Health` / `on change Health` / `on remove Health`
    Component {
        verb: Spanned<String>,
        component: Spanned<String>,
        span: Span,
    },
    /// `on construct Entity` / `on destroy Entity`
    Lifecycle { verb: Spanned<String>, span: Span },
    /// `on enable Input` / `on disable Input`
    PhaseState {
        verb: Spanned<String>,
        phase: Spanned<String>,
        span: Span,
    },
    /// `on Update` — a phase handler
    Phase { phase: Spanned<String>, span: Span },
}

#[derive(Clone, Debug)]
pub struct FuncBody {
    pub params: Vec<Param>,
    pub vararg: bool,
    pub ret: Option<Type>,
    pub body: Vec<Item>,
}

#[derive(Clone, Debug)]
pub enum Iterator {
    /// `query { ... }`, `Name query { ... }`, `@cached query { ... }`
    Query {
        world: Option<Spanned<String>>,
        cached: bool,
        name: Option<Spanned<String>>,
        terms: Vec<Term>,
        span: Span,
    },
    /// `events DamageDealt`
    Events {
        event: Spanned<String>,
        span: Span,
    },
    /// Any Luau iterator expression (`pairs(t)`, a local, ...).
    Expr(Expr),
}

/// One item of an ObjectBody (SPEC §1.3 comma rule).
#[derive(Clone, Debug)]
pub struct BodyItem {
    pub kind: BodyItemKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum BodyItemKind {
    /// `x = expr`
    Assign { name: Spanned<String>, value: Expr },
    /// `Hostile` — a bare tag/component name
    Bare { name: Spanned<String> },
    /// `ChildOf(player)`
    RelationCall {
        name: Spanned<String>,
        arg: RelationArg,
    },
    /// `DealsDamage(slime) = 25`
    RelationAssign {
        name: Spanned<String>,
        arg: RelationArg,
        value: Expr,
    },
    /// `x: number` inside a typed body
    TypedField { name: Spanned<String>, ty: Type },
}

#[derive(Clone, Debug)]
pub enum Expr {
    /// A literal or name, with its source range.
    Lit { text: String, span: Span },
    /// `a.b`, `a[b]`, `a:b`
    Index {
        base: Box<Expr>,
        key: Box<Expr>,
        method: bool,
        span: Span,
    },
    /// `f(args)` / `f{table}` / `f"string"`
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        /// True when the call used the bare-table or bare-string form.
        sugar: bool,
        span: Span,
    },
    /// `a + b`, `a and b`, ... — operator kept as source text
    Binary {
        lhs: Box<Expr>,
        op: String,
        rhs: Box<Expr>,
        span: Span,
    },
    /// `-x`, `not x`, `#x`
    Unary {
        op: String,
        operand: Box<Expr>,
        span: Span,
    },
    /// `{ k = v, ... }`
    Table { entries: Vec<TableEntry>, span: Span },
    /// `function(params) ... end`
    Func { func: FuncBody, span: Span },
    /// `(expr)`
    Paren { inner: Box<Expr>, span: Span },
    /// `entity [Name] [in Worlds] { ... }` in expression position
    /// (`local e = entity {}` — draft §2.4/§2.5).
    Entity {
        name: Option<Spanned<String>>,
        worlds: Vec<Spanned<String>>,
        body: Vec<BodyItem>,
        span: Span,
    },
    /// `query { ... }` / `Name query { ... }` / `@cached query { ... }`
    /// in expression position (draft §4.1/§4.3).
    Query {
        world: Option<Spanned<String>>,
        cached: bool,
        name: Option<Spanned<String>>,
        terms: Vec<Term>,
        span: Span,
    },
}

#[derive(Clone, Debug)]
pub enum TableEntry {
    /// `key = value` or `[key] = value`
    Pair { key: Expr, value: Expr },
    /// A positional value.
    Value(Expr),
}

impl Expr {
    pub fn span(&self) -> &Span {
        match self {
            Expr::Lit { span, .. }
            | Expr::Index { span, .. }
            | Expr::Call { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Table { span, .. }
            | Expr::Func { span, .. }
            | Expr::Paren { span, .. }
            | Expr::Entity { span, .. }
            | Expr::Query { span, .. } => span,
        }
    }
}

/// A value with its own span.
#[derive(Clone, Debug)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(value: T, span: Span) -> Self {
        Self { value, span }
    }
}
