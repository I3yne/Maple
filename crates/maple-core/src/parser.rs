//! Maple's parser: SPEC §16's grammar, token by token, with a span on
//! every node (R1-M2).
//!
//! Keywords are contextual (the lexer does not reserve them): `on`,
//! `query`, `entity`, ... are recognised from their position, so Luau that
//! uses the same words as variables keeps parsing. Luau statements and
//! expressions are parsed directly; Maple-only statements (`entity`,
//! `emit`, `on`, `observe`, query bodies, object bodies with the §1.3 comma
//! rule) are parsed on top. Failures are `MAPLE0102` (unexpected token,
//! D038) except the lexer's `MAPLE0101` and the lexer's `MAPLE0004` guard.

use crate::ast::*;
use crate::diagnostics::{Diagnostic, Result, Span};
use crate::lexer::{tokenize, Token};
use full_moon::tokenizer::TokenKind;
use std::path::Path;

/// Parse one `.mple` source into a [`File`].
pub fn parse(path: &Path, source: &str) -> Result<File> {
    let tokens = tokenize(path, source)?;
    let mut parser = Parser::new(path, source, &tokens);
    parser.file()
}

/// One non-trivia token with the facts the parser needs about it.
#[derive(Clone, Debug)]
struct Tok<'a> {
    text: &'a str,
    kind: TokenKind,
    span: Span,
    /// A newline separates this token from the previous non-trivia token.
    /// The §1.3 comma rule reads it.
    nl: bool,
}

struct Parser<'a> {
    path: &'a Path,
    source: &'a str,
    toks: Vec<Tok<'a>>,
    at: usize,
}

impl<'a> Parser<'a> {
    fn new(path: &'a Path, source: &'a str, tokens: &[Token<'a>]) -> Self {
        let mut toks = Vec::with_capacity(tokens.len());
        let mut last_line = 0usize;
        for token in tokens.iter().filter(|token| !token.trivia) {
            if token.kind == TokenKind::Eof {
                continue;
            }
            let nl = last_line != 0 && token.span.line != last_line;
            last_line = token.span.line;
            toks.push(Tok {
                text: token.text,
                kind: token.kind,
                span: token.span.clone(),
                nl,
            });
        }
        Self {
            path,
            source,
            toks,
            at: 0,
        }
    }

    // ----- cursor ---------------------------------------------------------

    fn peek(&self) -> Option<&Tok<'a>> {
        self.toks.get(self.at)
    }

    fn peek_n(&self, n: usize) -> Option<&Tok<'a>> {
        self.toks.get(self.at + n)
    }

    fn text(&self) -> &str {
        self.peek().map(|t| t.text).unwrap_or("")
    }

    fn text_n(&self, n: usize) -> &str {
        self.peek_n(n).map(|t| t.text).unwrap_or("")
    }

    fn eof(&self) -> bool {
        self.at >= self.toks.len()
    }

    fn bump(&mut self) -> Tok<'a> {
        let tok = self
            .peek()
            .cloned()
            .unwrap_or_else(|| Tok {
                text: "",
                kind: TokenKind::Eof,
                span: self.eof_span(),
                nl: false,
            });
        self.at += 1;
        tok
    }

    fn at(&self, text: &str) -> bool {
        self.text() == text
    }

    fn eat(&mut self, text: &str) -> bool {
        if self.at(text) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn nl(&self) -> bool {
        self.peek().map(|t| t.nl).unwrap_or(false)
    }

    fn eof_span(&self) -> Span {
        match self.toks.last() {
            Some(tok) => Span::new(self.source, tok.span.end, tok.span.end),
            None => Span::new(self.source, 0, 0),
        }
    }

    fn here_span(&self) -> Span {
        self.peek()
            .map(|t| t.span.clone())
            .unwrap_or_else(|| self.eof_span())
    }

    fn err<T>(&self, message: impl Into<String>, fix: &str) -> Result<T> {
        Err(Diagnostic::error(
            "MAPLE0102",
            self.path,
            self.source,
            self.here_span(),
            message,
            fix,
        )
        .into())
    }

    fn err_at<T>(&self, span: Span, message: impl Into<String>, fix: &str) -> Result<T> {
        Err(Diagnostic::error(
            "MAPLE0102",
            self.path,
            self.source,
            span,
            message,
            fix,
        )
        .into())
    }

    fn expect(&mut self, text: &str, fix: &str) -> Result<Span> {
        if self.at(text) {
            Ok(self.bump().span)
        } else {
            self.err(format!("expected `{text}`, found {}", self.describe()), fix)
        }
    }

    fn describe(&self) -> String {
        match self.peek() {
            None => "end of file".to_owned(),
            Some(tok) => format!("`{}`", tok.text),
        }
    }

    fn ident(&mut self, what: &str) -> Result<Spanned<String>> {
        if self.peek().map(|t| t.kind) == Some(TokenKind::Identifier) {
            let tok = self.bump();
            Ok(Spanned::new(tok.text.to_owned(), tok.span))
        } else {
            self.err(
                format!("expected {what}, found {}", self.describe()),
                "write an identifier here",
            )
        }
    }

    fn is_ident(&self) -> bool {
        self.peek().map(|t| t.kind) == Some(TokenKind::Identifier)
    }

    fn is_ident_n(&self, n: usize) -> bool {
        self.peek_n(n).map(|t| t.kind) == Some(TokenKind::Identifier)
    }

    // ----- file -----------------------------------------------------------

    fn file(&mut self) -> Result<File> {
        let side = if self.at("@") && matches!(self.text_n(1), "server" | "client" | "shared") {
            self.bump();
            let name = self.bump();
            let side = match name.text {
                "server" => Side::Server,
                "client" => Side::Client,
                _ => Side::Shared,
            };
            Some(SideMarker {
                side,
                span: name.span,
            })
        } else {
            None
        };

        if self.at("@") && matches!(self.text_n(1), "world" | "schedule") {
            self.bump();
            let kind = self.bump();
            let body = if kind.text == "world" {
                FileBody::World(self.world_decls()?)
            } else {
                FileBody::Schedule(self.schedule_stmts()?)
            };
            Ok(File { side, body })
        } else {
            Ok(File {
                side,
                body: FileBody::Code(self.items_until_eof()?),
            })
        }
    }

    fn items_until_eof(&mut self) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        while !self.eof() {
            if self.eat(";") {
                continue;
            }
            items.push(self.item()?);
        }
        Ok(items)
    }

    // ----- @world / @schedule files ---------------------------------------

    fn world_decls(&mut self) -> Result<Vec<WorldDecl>> {
        let mut decls = Vec::new();
        while !self.eof() {
            if !self.at("world") {
                return self.err(
                    format!(
                        "only `world` declarations may appear in an @world file, found {}",
                        self.describe()
                    ),
                    "delete this line or move it to a code file",
                );
            }
            let start = self.bump().span;
            let name = self.ident("a world name")?;
            let mut default = false;
            let mut end = name.span.clone();
            if self.at("{") {
                self.bump();
                default = self.at("default");
                if default {
                    self.bump();
                    self.expect("=", "write `default = true`")?;
                    self.expect("true", "only `default = true` is accepted")?;
                    self.eat(",");
                }
                end = self.expect("}", "close the world body with `}`")?;
            }
            decls.push(WorldDecl {
                name: name.value,
                default,
                span: Span::new(self.source, start.start, end.end),
            });
        }
        Ok(decls)
    }

    fn schedule_stmts(&mut self) -> Result<Vec<ScheduleStmt>> {
        let mut stmts = Vec::new();
        while !self.eof() {
            if self.eat(";") {
                continue;
            }
            if self.at("schedule") {
                let start = self.bump().span;
                let event = self.ident("a schedule event name")?;
                self.expect("{", "open the phase list with `{`")?;
                let mut phases = Vec::new();
                loop {
                    if self.eat(",") {
                        continue;
                    }
                    if self.at("}") {
                        break;
                    }
                    if self.eof() {
                        return self.err(
                            "the schedule phase list is missing `}`",
                            "close the list with `}`",
                        );
                    }
                    if self.nl() && phases.last().is_some() {
                        // newline separates phases; fall through to parse
                    }
                    let name = self.ident("a phase name")?;
                    if self.at("{") {
                        self.bump();
                        let dt_name = self.ident("`dt`")?;
                        if dt_name.value != "dt" {
                            return self.err_at(
                                dt_name.span,
                                format!("expected `dt`, found `{}`", dt_name.value),
                                "a fixed phase body is `{ name = dt }`",
                            );
                        }
                        self.expect("=", "write `dt = <seconds>`")?;
                        let name_start = name.span.start;
                        let dt = self.expr()?;
                        let end = self.expect("}", "close the fixed phase with `}`")?;
                        phases.push(Phase::Fixed {
                            name,
                            dt,
                            span: Span::new(self.source, name_start, end.end),
                        });
                    } else {
                        phases.push(Phase::Name(name));
                    }
                    // Phase lists take any separation: the draft writes them
                    // one per line, goldens write `schedule X { A B }`.
                    self.eat(",");
                }
                let end = self.expect("}", "close the phase list with `}`")?;
                stmts.push(ScheduleStmt::Schedule {
                    event,
                    phases,
                    span: Span::new(self.source, start.start, end.end),
                });
            } else if self.is_ident()
                && matches!(
                    self.text(),
                    "PreStartup" | "Startup" | "PostStartup" | "Ready"
                )
                && self.text_n(1) == "{"
            {
                let phase_tok = self.bump();
                self.bump(); // `{`
                let mut stems = Vec::new();
                loop {
                    if self.eat(",") {
                        continue;
                    }
                    if self.at("}") {
                        break;
                    }
                    if self.eof() {
                        return self.err(
                            "the startup file list is missing `}`",
                            "close the list with `}`",
                        );
                    }
                    stems.push(self.ident("a file stem")?);
                    // Same as phase lists: any separation.
                    self.eat(",");
                }
                let end = self.expect("}", "close the startup list with `}`")?;
                stmts.push(ScheduleStmt::Startup {
                    phase: phase_tok.text.to_owned(),
                    stems,
                    span: Span::new(self.source, phase_tok.span.start, end.end),
                });
            } else if matches!(self.text(), "enable" | "disable") && self.is_ident_n(1) {
                let word = self.bump();
                let enable = word.text == "enable";
                let name = self.ident("a phase name")?;
                stmts.push(ScheduleStmt::Enable {
                    enable,
                    name,
                    span: Span::new(self.source, word.span.start, self.toks[self.at - 1].span.end),
                });
            } else {
                return self.err(
                    format!(
                        "only schedule statements may appear in an @schedule file, found {}",
                        self.describe()
                    ),
                    "delete this line or move it to a code file",
                );
            }
        }
        Ok(stmts)
    }

    // ----- declarations and statements -------------------------------------

    fn item(&mut self) -> Result<Item> {
        if self.at("@") {
            let attributes = self.attributes()?;
            return self.decl_with_attributes(attributes).map(Item::Decl);
        }
        // Pattern-matched contextual keywords: the lookahead decides whether
        // the word starts a Maple construct or is ordinary Luau. The words
        // are copied first so the arms can borrow `self` mutably.
        let word = self.text().to_owned();
        let n1 = self.text_n(1).to_owned();
        let n2 = self.text_n(2).to_owned();
        let ident1 = self.is_ident_n(1);
        match word.as_str() {
            "component" if ident1 && matches!(n2.as_str(), "{" | ":") => {
                self.decl_with_attributes(Vec::new()).map(Item::Decl)
            }
            "tag" if ident1 => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "resource" if ident1 && matches!(n2.as_str(), "{" | ":") => {
                self.decl_with_attributes(Vec::new()).map(Item::Decl)
            }
            "struct" if ident1 && n2 == "{" => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "relation" if ident1 => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "event" if ident1 && n2 == "{" => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "signal" if ident1 && n2 == "(" => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "service" if ident1 || n1 == "{" => self.decl_with_attributes(Vec::new()).map(Item::Decl),
            "query" if n1 == "{" || (ident1 && n2 == "{") => {
                self.decl_with_attributes(Vec::new()).map(Item::Decl)
            }
            "entity" if (ident1 && matches!(n2.as_str(), "{" | "in")) || n1 == "{" || n1 == "in" => {
                self.entity_stmt().map(Item::Stmt)
            }
            "emit" if ident1 && n2 == "{" => self.emit_stmt().map(Item::Stmt),
            "on" => self.on_stmt().map(Item::Stmt),
            "observe" if matches!(n1.as_str(), "enter" | "leave") => {
                self.observe_stmt().map(Item::Stmt)
            }
            "enable" | "disable" if ident1 => self.enable_stmt().map(Item::Stmt),
            "local" => self.local_stmt().map(Item::Stmt),
            "function" => self.function_stmt().map(Item::Stmt),
            "if" => self.if_stmt().map(Item::Stmt),
            "while" => self.while_stmt().map(Item::Stmt),
            "repeat" => self.repeat_stmt().map(Item::Stmt),
            "for" => self.for_stmt().map(Item::Stmt),
            "do" => self.do_stmt().map(Item::Stmt),
            "return" => self.return_stmt().map(Item::Stmt),
            "break" => {
                let span = self.bump().span;
                Ok(Item::Stmt(Stmt::Break { span }))
            }
            "continue" => {
                let span = self.bump().span;
                Ok(Item::Stmt(Stmt::Continue { span }))
            }
            _ => self.expr_stmt().map(Item::Stmt),
        }
    }

    fn attributes(&mut self) -> Result<Vec<Attribute>> {
        let mut attributes = Vec::new();
        while self.at("@") {
            let start = self.bump().span;
            let name = self.ident("an attribute name")?;
            let mut args = Vec::new();
            let mut end = name.span.clone();
            if self.at("(") {
                self.bump();
                loop {
                    if self.eat(",") {
                        continue;
                    }
                    if self.at(")") {
                        break;
                    }
                    if self.eof() {
                        return self.err(
                            "the attribute argument list is missing `)`",
                            "close the list with `)`",
                        );
                    }
                    args.push(self.attr_arg()?);
                    if !self.eat(",") && !self.at(")") {
                        return self.err(
                            format!(
                                "attribute arguments must be separated by commas, found {}",
                                self.describe()
                            ),
                            "separate arguments with commas",
                        );
                    }
                }
                end = self.expect(")", "close the attribute arguments with `)`")?;
            }
            attributes.push(Attribute {
                name,
                args,
                span: Span::new(self.source, start.start, end.end),
            });
        }
        Ok(attributes)
    }

    fn attr_arg(&mut self) -> Result<AttrArg> {
        match self.peek().map(|t| (t.kind, t.text)) {
            Some((TokenKind::StringLiteral, _)) => {
                let tok = self.bump();
                Ok(AttrArg::Str(Spanned::new(tok.text.to_owned(), tok.span)))
            }
            Some((TokenKind::Number, _)) => {
                let tok = self.bump();
                Ok(AttrArg::Number(Spanned::new(
                    tok.text.to_owned(),
                    tok.span,
                )))
            }
            Some((TokenKind::Identifier, _)) => {
                let from = self.bump();
                if self.at("->") {
                    self.bump();
                    let to = self.ident("the right side of the direction")?;
                    Ok(AttrArg::Direction {
                        span: Span::new(self.source, from.span.start, to.span.end),
                        from: Spanned::new(from.text.to_owned(), from.span),
                        to,
                    })
                } else {
                    Ok(AttrArg::Ident(Spanned::new(
                        from.text.to_owned(),
                        from.span,
                    )))
                }
            }
            _ => self.err(
                format!("expected an attribute argument, found {}", self.describe()),
                "arguments are names, strings, numbers, or `from -> to`",
            ),
        }
    }

    fn decl_with_attributes(&mut self, attributes: Vec<Attribute>) -> Result<Decl> {
        let start = attributes
            .first()
            .map(|a| a.span.clone())
            .unwrap_or_else(|| self.here_span());
        let word = self.text().to_owned();
        let kind = match word.as_str() {
            "component" => {
                self.bump();
                let name = self.ident("a component name")?;
                let body = if self.eat(":") {
                    TypeBody::Named(self.ty()?)
                } else {
                    TypeBody::Fields(self.object_body()?)
                };
                DeclKind::Component { name, body }
            }
            "tag" => {
                self.bump();
                let name = self.ident("a tag name")?;
                DeclKind::Tag { name }
            }
            "resource" => {
                self.bump();
                let name = self.ident("a resource name")?;
                let body = if self.eat(":") {
                    TypeBody::Named(self.ty()?)
                } else {
                    TypeBody::Fields(self.object_body()?)
                };
                DeclKind::Resource { name, body }
            }
            "struct" => {
                let start = self.bump().span;
                let name = self.ident("a struct name")?;
                self.expect("{", "open the struct body with `{`")?;
                let mut fields = Vec::new();
                loop {
                    if self.eat(",") {
                        continue;
                    }
                    if self.at("}") {
                        break;
                    }
                    if self.eof() {
                        return self.err(
                            "the struct body is missing `}`",
                            "close the body with `}`",
                        );
                    }
                    fields.push(self.ident("a component or tag name")?);
                    if !self.eat(",") && !self.nl() && !self.at("}") {
                        return self.err(
                            format!(
                                "names in a one-line struct body must be separated by commas, found {}",
                                self.describe()
                            ),
                            "put each name on its own line, or separate them with commas",
                        );
                    }
                }
                let end = self.expect("}", "close the struct body with `}`")?;
                return Ok(Decl {
                    attributes,
                    kind: DeclKind::Struct {
                        name,
                        fields,
                        span: Span::new(self.source, start.start, end.end),
                    },
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            "relation" => {
                self.bump();
                let name = self.ident("a relation name")?;
                let ty = if self.eat(":") { Some(self.ty()?) } else { None };
                DeclKind::Relation { name, ty }
            }
            "event" => {
                let start = self.bump().span;
                let name = self.ident("an event name")?;
                self.expect("{", "open the event body with `{`")?;
                let fields = self.object_body_after_brace()?;
                let end = self.toks[self.at - 1].span.clone();
                return Ok(Decl {
                    attributes,
                    kind: DeclKind::Event {
                        name,
                        fields,
                        span: Span::new(self.source, start.start, end.end),
                    },
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            "signal" => {
                let start = self.bump().span;
                let name = self.ident("a signal name")?;
                self.expect("(", "open the signal parameters with `(`")?;
                let params = self.params_after_paren()?;
                let end = self.toks[self.at - 1].span.clone();
                return Ok(Decl {
                    attributes,
                    kind: DeclKind::Signal {
                        name,
                        params,
                        span: Span::new(self.source, start.start, end.end),
                    },
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            "query" => {
                let start = self.bump().span;
                let name = if self.is_ident() && self.text_n(1) == "{" {
                    Some(self.ident("a query name")?)
                } else {
                    None
                };
                let body = self.query_body()?;
                let end = self.toks[self.at - 1].span.clone();
                return Ok(Decl {
                    attributes,
                    kind: DeclKind::Query {
                        name,
                        body,
                        span: Span::new(self.source, start.start, end.end),
                    },
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            "service" => {
                let start = self.bump().span;
                let mut names = Vec::new();
                let mut block_end = None;
                if self.eat("{") {
                    loop {
                        if self.eat(",") {
                            continue;
                        }
                        if self.at("}") {
                            block_end = Some(self.bump().span);
                            break;
                        }
                        if self.eof() {
                            return self.err(
                                "the service block is missing `}`",
                                "close the block with `}`",
                            );
                        }
                        names.push(self.ident("a service name")?);
                        if !self.eat(",") && !self.nl() && !self.at("}") {
                            return self.err(
                                format!(
                                    "service names in a one-line block must be separated by commas, found {}",
                                    self.describe()
                                ),
                                "put each name on its own line, or separate them with commas",
                            );
                        }
                    }
                } else {
                    names.push(self.ident("a service name")?);
                    loop {
                        if self.eat(",") {
                            names.push(self.ident("a service name")?);
                        } else if self.nl() || self.eof() {
                            break;
                        } else if self.is_ident() {
                            names.push(self.ident("a service name")?);
                        } else {
                            return self.err(
                                format!(
                                    "expected a service name or the end of the line, found {}",
                                    self.describe()
                                ),
                                "write service names separated by spaces, one line each",
                            );
                        }
                    }
                }
                let end = block_end.unwrap_or_else(|| self.toks[self.at - 1].span.clone());
                return Ok(Decl {
                    attributes,
                    kind: DeclKind::Service {
                        names,
                        span: Span::new(self.source, start.start, end.end),
                    },
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            _ => {
                return self.err(
                    format!(
                        "expected a declaration, found {}",
                        self.describe()
                    ),
                    "a declaration starts with component, tag, resource, struct, relation, event, signal, query, or service",
                )
            }
        };
        let end = self.toks[self.at - 1].span.clone();
        Ok(Decl {
            attributes,
            kind,
            span: Span::new(self.source, start.start, end.end),
        })
    }

    // ----- statements -------------------------------------------------------

    fn entity_stmt(&mut self) -> Result<Stmt> {
        let (start, name, worlds, body, end) = self.entity_rest()?;
        Ok(Stmt::Entity {
            name,
            worlds,
            body,
            span: Span::new(self.source, start.start, end),
        })
    }

    /// Shared by the statement form and the expression form
    /// (`local e = entity {}`). Returns (start span, name, worlds, body, end).
    fn entity_rest(
        &mut self,
    ) -> Result<(Span, Option<Spanned<String>>, Vec<Spanned<String>>, Vec<BodyItem>, usize)> {
        let start = self.bump().span; // `entity`
        let name = if self.is_ident() && matches!(self.text_n(1), "{" | "in") {
            Some(self.ident("an entity name")?)
        } else {
            None
        };
        let mut worlds = Vec::new();
        if self.eat("in") {
            loop {
                worlds.push(self.ident("a world name")?);
                if !self.eat(",") {
                    break;
                }
            }
        }
        let body = self.object_body()?;
        let end = self.toks[self.at - 1].span.end;
        Ok((start, name, worlds, body, end))
    }

    fn emit_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `emit`
        let event = self.ident("an event name")?;
        let body = self.object_body()?;
        let mut audience = None;
        let mut except = None;
        let mut end = self.toks[self.at - 1].span.end;
        if self.at("to") {
            self.bump();
            audience = Some(self.audience_list(&["except"])?);
            end = self.toks[self.at - 1].span.end;
        }
        if self.at("except") {
            self.bump();
            except = Some(self.audience_list(&[])?);
            end = self.toks[self.at - 1].span.end;
        }
        Ok(Stmt::Emit {
            event,
            body,
            audience,
            except,
            span: Span::new(self.source, start.start, end),
        })
    }

    /// `to player, other` / `to { p1, p2 }` — stops at a newline or a
    /// stop word (`except`).
    fn audience_list(&mut self, stop: &[&str]) -> Result<Vec<Expr>> {
        let mut list = Vec::new();
        loop {
            if self.eof() || self.nl() || stop.contains(&self.text()) || !self.starts_expr() {
                break;
            }
            list.push(self.expr()?);
            if !self.eat(",") {
                break;
            }
        }
        if list.is_empty() {
            return self.err(
                "expected an audience after `to`/`except`",
                "name a Player, or write `{ player1, player2 }`",
            );
        }
        Ok(list)
    }

    fn on_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `on`
        let head = self.hook_head()?;
        let params = self.params()?;
        let body = self.block_until_end("on")?;
        let end = self.toks[self.at - 1].span.end;
        Ok(Stmt::On {
            head,
            params,
            body,
            span: Span::new(self.source, start.start, end),
        })
    }

    /// SPEC §6.1 disambiguation: `add/change/remove` + identifier is a
    /// component hook, `construct/destroy Entity` a lifecycle hook,
    /// `enable/disable` + identifier a phase-state hook, anything else a
    /// phase handler.
    fn hook_head(&mut self) -> Result<HookHead> {
        let first = self.ident("a hook or phase name")?;
        let span_start = first.span.clone();
        match first.value.as_str() {
            "add" | "change" | "remove" if self.is_ident() => {
                let component = self.ident("a component name")?;
                Ok(HookHead::Component {
                    span: Span::new(self.source, span_start.start, component.span.end),
                    verb: first,
                    component,
                })
            }
            "construct" | "destroy" if self.at("Entity") => {
                let entity = self.bump();
                Ok(HookHead::Lifecycle {
                    span: Span::new(self.source, span_start.start, entity.span.end),
                    verb: first,
                })
            }
            "enable" | "disable" if self.is_ident() => {
                let phase = self.ident("a phase name")?;
                Ok(HookHead::PhaseState {
                    span: Span::new(self.source, span_start.start, phase.span.end),
                    verb: first,
                    phase,
                })
            }
            _ => Ok(HookHead::Phase {
                span: span_start.clone(),
                phase: first,
            }),
        }
    }

    fn observe_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `observe`
        let enter = if self.eat("enter") {
            true
        } else if self.eat("leave") {
            false
        } else {
            return self.err(
                format!("expected `enter` or `leave`, found {}", self.describe()),
                "write `observe enter ...` or `observe leave ...`",
            );
        };
        let query = self.query_body()?;
        let params = self.params()?;
        let body = self.block_until_end("observe")?;
        let end = self.toks[self.at - 1].span.end;
        Ok(Stmt::Observe {
            enter,
            query,
            params,
            body,
            span: Span::new(self.source, start.start, end),
        })
    }

    fn enable_stmt(&mut self) -> Result<Stmt> {
        let word = self.bump();
        let enable = word.text == "enable";
        let name = self.ident("a phase name")?;
        Ok(Stmt::Enable {
            enable,
            name,
            span: Span::new(self.source, word.span.start, self.toks[self.at - 1].span.end),
        })
    }

    fn local_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `local`
        if self.at("function") {
            self.bump();
            let name = self.ident("a function name")?;
            let func = self.func_body()?;
            let end = self.toks[self.at - 1].span.end;
            return Ok(Stmt::Local {
                name,
                ty: None,
                value: None,
                func: Some(func),
                span: Span::new(self.source, start.start, end),
            });
        }
        let name = self.ident("a variable name")?;
        let ty = if self.eat(":") { Some(self.ty()?) } else { None };
        let value = if self.eat("=") {
            Some(self.expr()?)
        } else {
            None
        };
        if value.is_none() && ty.is_none() {
            return self.err(
                "a `local` needs a type, an initialiser, or both",
                "write `local name = value`",
            );
        }
        Ok(Stmt::Local {
            name,
            ty,
            value,
            func: None,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn function_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `function`
        let mut name = Expr::Lit {
            text: self.ident("a function name")?.value,
            span: self.toks[self.at - 1].span.clone(),
        };
        loop {
            if self.eat(".") {
                let field = self.ident("a field name")?;
                let span = Span::new(self.source, name.span().start, field.span.end);
                name = Expr::Index {
                    base: Box::new(name),
                    key: Box::new(Expr::Lit {
                        text: field.value,
                        span: field.span,
                    }),
                    method: false,
                    span,
                };
            } else if self.eat(":") {
                let field = self.ident("a method name")?;
                let span = Span::new(self.source, name.span().start, field.span.end);
                name = Expr::Index {
                    base: Box::new(name),
                    key: Box::new(Expr::Lit {
                        text: field.value,
                        span: field.span,
                    }),
                    method: true,
                    span,
                };
            } else {
                break;
            }
        }
        let func = self.func_body()?;
        let end = self.toks[self.at - 1].span.end;
        Ok(Stmt::Function {
            name,
            func,
            span: Span::new(self.source, start.start, end),
        })
    }

    fn if_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `if`
        let mut arms = Vec::new();
        let mut otherwise = None;
        loop {
            let cond = self.expr()?;
            self.expect("then", "write `then` after the condition")?;
            let body = self.block_until(&["elseif", "else", "end"], "if")?;
            arms.push((cond, body));
            if self.eat("elseif") {
                continue;
            }
            if self.eat("else") {
                otherwise = Some(self.block_until(&["end"], "else")?);
            }
            self.expect("end", "close the `if` with `end`")?;
            break;
        }
        Ok(Stmt::If {
            arms,
            otherwise,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn while_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span;
        let cond = self.expr()?;
        self.expect("do", "write `do` after the condition")?;
        let body = self.block_until_end("while")?;
        Ok(Stmt::While {
            cond,
            body,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn repeat_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span;
        let body = self.block_until(&["until"], "repeat")?;
        self.expect("until", "close the `repeat` with `until`")?;
        let cond = self.expr()?;
        Ok(Stmt::Repeat {
            body,
            cond,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn do_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span;
        let body = self.block_until_end("do")?;
        Ok(Stmt::Do {
            body,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn for_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span; // `for`
        let first = self.ident("a loop variable")?;
        if self.eat("=") {
            // numeric for
            let start_val = self.expr()?;
            self.expect(",", "separate the bounds with `,`")?;
            let stop_val = self.expr()?;
            let step = if self.eat(",") {
                Some(self.expr()?)
            } else {
                None
            };
            self.expect("do", "write `do` after the bounds")?;
            let body = self.block_until_end("for")?;
            return Ok(Stmt::ForNum {
                name: first,
                start: start_val,
                stop: stop_val,
                step,
                body,
                span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
            });
        }
        let mut names = vec![first];
        while self.eat(",") {
            names.push(self.ident("a loop variable")?);
        }
        self.expect("in", "write `in` after the loop variables")?;
        let iter = self.iterator()?;
        self.expect("do", "write `do` after the iterator")?;
        let body = self.block_until_end("for")?;
        Ok(Stmt::ForIn {
            names,
            iter,
            body,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    /// The iterator of a `for ... in` loop: a Maple query, `events Name`,
    /// or any Luau iterator expression.
    fn iterator(&mut self) -> Result<Iterator> {
        let start = self.here_span();
        if self.at("events") && self.is_ident_n(1) {
            self.bump();
            let event = self.ident("an event name")?;
            return Ok(Iterator::Events {
                span: Span::new(self.source, start.start, event.span.end),
                event,
            });
        }
        let mut cached = false;
        let mut world = None;
        if self.at("@") {
            self.bump();
            let attr = self.ident("an attribute name")?;
            if attr.value != "cached" {
                return self.err_at(
                    attr.span,
                    format!("expected `cached`, found `{}`", attr.value),
                    "the only query attribute is `@cached`",
                );
            }
            cached = true;
            if !(self.is_ident() && self.text_n(1) == "query") && !self.at("query") {
                return self.err(
                    "`@cached` may only prefix a query",
                    "write `@cached query { ... }`",
                );
            }
        }
        if self.is_ident() && self.text_n(1) == "query" {
            world = Some(self.ident("a world name")?);
            self.bump(); // `query`
        } else if !self.at("query") {
            // A general Luau iterator expression (`pairs(t)`, a local, ...).
            return Ok(Iterator::Expr(self.expr()?));
        } else {
            self.bump(); // `query`
        }
        let name = if self.is_ident() && self.text_n(1) == "{" {
            Some(self.ident("a query name")?)
        } else {
            None
        };
        let terms = self.query_body()?;
        let end = self.toks[self.at - 1].span.end;
        Ok(Iterator::Query {
            world,
            cached,
            name,
            terms,
            span: Span::new(self.source, start.start, end),
        })
    }

    fn return_stmt(&mut self) -> Result<Stmt> {
        let start = self.bump().span;
        let mut values = Vec::new();
        if self.starts_expr() && !self.nl() {
            loop {
                values.push(self.expr()?);
                if !self.eat(",") {
                    break;
                }
            }
        }
        Ok(Stmt::Return {
            values,
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
        })
    }

    fn expr_stmt(&mut self) -> Result<Stmt> {
        let start = self.here_span();
        let expr = self.expr()?;
        let op = match self.text() {
            "=" => Some(AssignOp::Set),
            "+=" => Some(AssignOp::Add),
            "-=" => Some(AssignOp::Sub),
            "*=" => Some(AssignOp::Mul),
            "/=" => Some(AssignOp::Div),
            "//=" => Some(AssignOp::Div),
            "%=" => Some(AssignOp::Mod),
            "^=" => Some(AssignOp::Pow),
            "..=" => Some(AssignOp::Concat),
            _ => None,
        };
        if let Some(op) = op {
            self.bump();
            let value = self.expr()?;
            let span = Span::new(
                self.source,
                start.start,
                value.span().end,
            );
            return Ok(Stmt::Assign {
                target: expr,
                op,
                value,
                span,
            });
        }
        if !matches!(expr, Expr::Call { .. }) {
            return self.err_at(
                start,
                "expected a function call or an assignment",
                "a statement is a call like `f(x)`, an assignment like `x = 1`, or a Maple statement",
            );
        }
        Ok(Stmt::Expr {
            span: Span::new(self.source, start.start, self.toks[self.at - 1].span.end),
            expr,
        })
    }

    // ----- blocks ----------------------------------------------------------

    /// Parse statements until one of `stop` (not consumed) or EOF.
    fn block_until(&mut self, stop: &[&str], what: &str) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        loop {
            if stop.contains(&self.text()) {
                return Ok(items);
            }
            if self.eof() {
                return self.err(
                    format!("expected `{}` to close the {what} block, found end of file", stop[0]),
                    &format!("close the block with `{}`", stop[0]),
                );
            }
            if self.eat(";") {
                continue;
            }
            items.push(self.item()?);
        }
    }

    /// A block that ends with (and consumes) `end`.
    fn block_until_end(&mut self, what: &str) -> Result<Vec<Item>> {
        let items = self.block_until(&["end"], what)?;
        self.expect("end", "close the block with `end`")?;
        Ok(items)
    }

    // ----- bodies ----------------------------------------------------------

    /// `{ ... }` object body with the §1.3 comma rule: items are separated
    /// by commas or newlines (commas optional across lines, required on one).
    fn object_body(&mut self) -> Result<Vec<BodyItem>> {
        self.expect("{", "open the body with `{`")?;
        self.object_body_after_brace()
    }

    fn object_body_after_brace(&mut self) -> Result<Vec<BodyItem>> {
        let mut items = Vec::new();
        loop {
            if self.eat(",") {
                continue;
            }
            if self.at("}") {
                self.bump();
                return Ok(items);
            }
            if self.eof() {
                return self.err("the body is missing `}`", "close the body with `}`");
            }
            items.push(self.body_item()?);
            if !self.eat(",") && !self.nl() && !self.at("}") {
                return self.err(
                    format!(
                        "items in a one-line body must be separated by commas, found {}",
                        self.describe()
                    ),
                    "separate items with commas, or put each item on its own line",
                );
            }
        }
    }

    fn body_item(&mut self) -> Result<BodyItem> {
        let start = self.here_span();
        let name = self.ident("a body item name")?;
        if self.at("(") {
            let arg = self.relation_arg()?;
            if self.eat("=") {
                let value = self.expr()?;
                let end = value.span().end;
                return Ok(BodyItem {
                    kind: BodyItemKind::RelationAssign { name, arg, value },
                    span: Span::new(self.source, start.start, end),
                });
            }
            let end = self.toks[self.at - 1].span.end;
            return Ok(BodyItem {
                kind: BodyItemKind::RelationCall { name, arg },
                span: Span::new(self.source, start.start, end),
            });
        }
        if self.eat("=") {
            let value = self.expr()?;
            let end = value.span().end;
            return Ok(BodyItem {
                kind: BodyItemKind::Assign { name, value },
                span: Span::new(self.source, start.start, end),
            });
        }
        if self.eat(":") {
            let ty = self.ty()?;
            let end = ty.span().end;
            return Ok(BodyItem {
                kind: BodyItemKind::TypedField { name, ty },
                span: Span::new(self.source, start.start, end),
            });
        }
        let end = self.toks[self.at - 1].span.end;
        Ok(BodyItem {
            kind: BodyItemKind::Bare { name },
            span: Span::new(self.source, start.start, end),
        })
    }

    /// `(player)` / `(_)` — a relation argument, or the wildcard target.
    fn relation_arg(&mut self) -> Result<RelationArg> {
        self.expect("(", "open the relation argument with `(`")?;
        if self.at("_") && self.text_n(1) == ")" {
            let span = self.bump().span;
            self.bump();
            return Ok(RelationArg::Wildcard(span));
        }
        let expr = self.expr()?;
        self.expect(")", "close the relation argument with `)`")?;
        Ok(RelationArg::Expr(expr))
    }

    /// `{ term, ... }` query body with the §1.3 comma rule and the §4.2
    /// lexing rule: no binary operators inside, prefixes bind one term.
    fn query_body(&mut self) -> Result<Vec<Term>> {
        self.expect("{", "open the query body with `{`")?;
        let mut terms = Vec::new();
        loop {
            if self.eat(",") {
                continue;
            }
            if self.at("}") {
                self.bump();
                return Ok(terms);
            }
            if self.eof() {
                return self.err(
                    "the query body is missing `}`",
                    "close the query body with `}`",
                );
            }
            terms.push(self.term()?);
            if !self.eat(",") && !self.nl() && !self.at("}") {
                return self.err(
                    format!(
                        "query terms in a one-line body must be separated by commas, found {}",
                        self.describe()
                    ),
                    "separate terms with commas, or put each term on its own line",
                );
            }
        }
    }

    fn term(&mut self) -> Result<Term> {
        let start = self.here_span();
        let prefix = match self.text() {
            "-" => {
                self.bump();
                Some(TermPrefix::ReadOnly)
            }
            "!" => {
                self.bump();
                Some(TermPrefix::Without)
            }
            "&" => {
                self.bump();
                Some(TermPrefix::With)
            }
            "?" => {
                self.bump();
                Some(TermPrefix::Optional)
            }
            "+" => {
                self.bump();
                // SPEC §4.2 (O-14a): `+` is the optional alias, not
                // "positive"; v1's reading was wrong.
                Some(TermPrefix::Optional)
            }
            // Contextual keyword prefixes: only when another name follows.
            "read" | "const" if self.is_ident_n(1) => {
                self.bump();
                Some(TermPrefix::ReadOnly)
            }
            "without" if self.is_ident_n(1) => {
                self.bump();
                Some(TermPrefix::Without)
            }
            "with" if self.is_ident_n(1) => {
                self.bump();
                Some(TermPrefix::With)
            }
            _ => None,
        };
        let name = self.ident("a query term")?;
        let mut arg = None;
        if self.at("(") {
            arg = Some(self.relation_arg()?);
        }
        let end = self.toks[self.at - 1].span.end;
        Ok(Term {
            prefix,
            name,
            arg,
            span: Span::new(self.source, start.start, end),
        })
    }

    // ----- parameters and types ---------------------------------------------

    fn params(&mut self) -> Result<Vec<Param>> {
        self.expect("(", "open the parameter list with `(`")?;
        self.params_after_paren()
    }

    fn params_after_paren(&mut self) -> Result<Vec<Param>> {
        let mut params = Vec::new();
        loop {
            if self.eat(",") {
                continue;
            }
            if self.at(")") {
                self.bump();
                return Ok(params);
            }
            if self.eof() {
                return self.err(
                    "the parameter list is missing `)`",
                    "close the parameter list with `)`",
                );
            }
            if self.at("...") {
                self.bump();
                continue;
            }
            let name = self.ident("a parameter name")?;
            let ty = if self.eat(":") { Some(self.ty()?) } else { None };
            params.push(Param { name, ty });
            if !self.eat(",") && !self.at(")") {
                return self.err(
                    format!(
                        "parameters must be separated by commas, found {}",
                        self.describe()
                    ),
                    "separate parameters with commas",
                );
            }
        }
    }

    /// `function(params) [: Type] ... end` — the `function` keyword is
    /// already consumed by the caller.
    fn func_body(&mut self) -> Result<FuncBody> {
        let params = self.params()?;
        let ret = if self.eat(":") { Some(self.ty()?) } else { None };
        let body = self.block_until_end("function")?;
        Ok(FuncBody {
            params,
            vararg: false,
            ret,
            body,
        })
    }

    fn ty(&mut self) -> Result<Type> {
        let start = self.here_span();
        if self.at("{") {
            self.bump();
            // `{ x: number, ... }` table type, `{ string }` array type.
            if self.is_ident() && self.text_n(1) == ":" {
                let mut fields = Vec::new();
                loop {
                    if self.eat(",") {
                        continue;
                    }
                    if self.at("}") {
                        break;
                    }
                    if self.eof() {
                        return self.err("the type is missing `}`", "close the type with `}`");
                    }
                    let name = self.ident("a field name")?;
                    self.expect(":", "write `field: type`")?;
                    let ty = self.ty()?;
                    let end = ty.span().end;
                    fields.push(Field {
                        span: Span::new(self.source, name.span.start, end),
                        name,
                        ty: Some(ty),
                        value: None,
                    });
                    if !self.eat(",") && !self.nl() && !self.at("}") {
                        return self.err(
                            format!(
                                "type fields in a one-line type must be separated by commas, found {}",
                                self.describe()
                            ),
                            "separate fields with commas, or put each field on its own line",
                        );
                    }
                }
                let end = self.expect("}", "close the type with `}`")?;
                return Ok(Type::Table {
                    fields,
                    array: false,
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            if self.at("}") {
                let end = self.bump().span;
                return Ok(Type::Table {
                    fields: Vec::new(),
                    array: true,
                    span: Span::new(self.source, start.start, end.end),
                });
            }
            let element = self.ty()?;
            let end = self.expect("}", "close the array type with `}`")?;
            return Ok(Type::Table {
                fields: vec![Field {
                    span: element.span().clone(),
                    name: Spanned::new("".to_owned(), element.span().clone()),
                    ty: Some(element),
                    value: None,
                }],
                array: true,
                span: Span::new(self.source, start.start, end.end),
            });
        }
        let first = self.ident("a type name")?;
        let mut path = vec![first];
        while self.eat(".") {
            path.push(self.ident("a type name")?);
        }
        let end = self.toks[self.at - 1].span.end;
        Ok(Type::Named {
            path,
            span: Span::new(self.source, start.start, end),
        })
    }

    // ----- expressions -------------------------------------------------------

    fn starts_expr(&self) -> bool {
        match self.peek() {
            None => false,
            Some(tok) => match tok.kind {
                TokenKind::Identifier
                | TokenKind::Number
                | TokenKind::StringLiteral
                | TokenKind::InterpolatedString => true,
                TokenKind::Symbol => matches!(
                    tok.text,
                    "(" | "{" | "-" | "not" | "#" | "true" | "false" | "nil" | "function" | "@"
                        | "entity" | "query"
                ),
                _ => false,
            },
        }
    }

    fn expr(&mut self) -> Result<Expr> {
        self.expr_or()
    }

    fn expr_or(&mut self) -> Result<Expr> {
        let mut lhs = self.expr_and()?;
        while self.at("or") {
            self.bump();
            let rhs = self.expr_and()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            lhs = Expr::Binary {
                lhs: Box::new(lhs),
                op: "or".to_owned(),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn expr_and(&mut self) -> Result<Expr> {
        let mut lhs = self.expr_cmp()?;
        while self.at("and") {
            self.bump();
            let rhs = self.expr_cmp()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            lhs = Expr::Binary {
                lhs: Box::new(lhs),
                op: "and".to_owned(),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn expr_cmp(&mut self) -> Result<Expr> {
        let mut lhs = self.expr_concat()?;
        while matches!(self.text(), "<" | ">" | "<=" | ">=" | "~=" | "==") {
            let op = self.bump().text.to_owned();
            let rhs = self.expr_concat()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            lhs = Expr::Binary {
                lhs: Box::new(lhs),
                op,
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn expr_concat(&mut self) -> Result<Expr> {
        let lhs = self.expr_add()?;
        if self.at("..") {
            self.bump();
            let rhs = self.expr_concat()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            return Ok(Expr::Binary {
                lhs: Box::new(lhs),
                op: "..".to_owned(),
                rhs: Box::new(rhs),
                span,
            });
        }
        Ok(lhs)
    }

    fn expr_add(&mut self) -> Result<Expr> {
        let mut lhs = self.expr_mul()?;
        while matches!(self.text(), "+" | "-") {
            let op = self.bump().text.to_owned();
            let rhs = self.expr_mul()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            lhs = Expr::Binary {
                lhs: Box::new(lhs),
                op,
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn expr_mul(&mut self) -> Result<Expr> {
        let mut lhs = self.expr_unary()?;
        while matches!(self.text(), "*" | "/" | "//" | "%") {
            let op = self.bump().text.to_owned();
            let rhs = self.expr_unary()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            lhs = Expr::Binary {
                lhs: Box::new(lhs),
                op,
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn expr_unary(&mut self) -> Result<Expr> {
        if matches!(self.text(), "-" | "not" | "#") {
            let op = self.bump();
            let operand = self.expr_unary()?;
            let span = Span::new(self.source, op.span.start, operand.span().end);
            return Ok(Expr::Unary {
                op: op.text.to_owned(),
                operand: Box::new(operand),
                span,
            });
        }
        self.expr_power()
    }

    fn expr_power(&mut self) -> Result<Expr> {
        let lhs = self.postfix()?;
        if self.at("^") {
            self.bump();
            let rhs = self.expr_unary()?;
            let span = Span::new(self.source, lhs.span().start, rhs.span().end);
            return Ok(Expr::Binary {
                lhs: Box::new(lhs),
                op: "^".to_owned(),
                rhs: Box::new(rhs),
                span,
            });
        }
        Ok(lhs)
    }

    fn postfix(&mut self) -> Result<Expr> {
        let mut expr = self.primary()?;
        loop {
            if self.at(".") || self.at(":") {
                let method = self.bump().text == ":";
                let field = self.ident("a field name")?;
                let span = Span::new(self.source, expr.span().start, field.span.end);
                expr = Expr::Index {
                    base: Box::new(expr),
                    key: Box::new(Expr::Lit {
                        text: field.value,
                        span: field.span,
                    }),
                    method,
                    span,
                };
            } else if self.at("[") {
                self.bump();
                let key = self.expr()?;
                let end = self.expect("]", "close the index with `]`")?;
                let span = Span::new(self.source, expr.span().start, end.end);
                expr = Expr::Index {
                    base: Box::new(expr),
                    key: Box::new(key),
                    method: false,
                    span,
                };
            } else if self.at("(") {
                self.bump();
                let (args, end) = self.call_args_after_paren()?;
                let span = Span::new(self.source, expr.span().start, end);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args,
                    sugar: false,
                    span,
                };
            } else if self.at("{") && is_prefixexp(&expr) {
                // `f { ... }` — Luau's bare-table call sugar.
                let call_start = expr.span().start;
                let body = self.object_body()?;
                let end = self.toks[self.at - 1].span.end;
                let span = Span::new(self.source, call_start, end);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args: vec![Expr::Table {
                        entries: body
                            .into_iter()
                            .map(|item| match item.kind {
                                BodyItemKind::Assign { name, value } => TableEntry::Pair {
                                    key: Expr::Lit {
                                        text: name.value,
                                        span: name.span,
                                    },
                                    value,
                                },
                                // Bare and relation items are not valid table
                                // fields; keep the source position honest.
                                other => TableEntry::Value(Expr::Lit {
                                    text: format!("{other:?}"),
                                    span: item.span,
                                }),
                            })
                            .collect(),
                        span: Span::new(self.source, call_start, end),
                    }],
                    sugar: true,
                    span,
                };
            } else if matches!(
                self.peek().map(|t| t.kind),
                Some(TokenKind::StringLiteral) | Some(TokenKind::InterpolatedString)
            ) && is_prefixexp(&expr) {
                // `f "text"` / `f [[text]]` — bare-string call sugar.
                let text = self.bump();
                let span = Span::new(self.source, expr.span().start, text.span.end);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args: vec![Expr::Lit {
                        text: text.text.to_owned(),
                        span: text.span,
                    }],
                    sugar: true,
                    span,
                };
            } else {
                return Ok(expr);
            }
        }
    }

    fn call_args_after_paren(&mut self) -> Result<(Vec<Expr>, usize)> {
        let mut args = Vec::new();
        loop {
            if self.eat(",") {
                continue;
            }
            if self.at(")") {
                let end = self.bump().span.end;
                return Ok((args, end));
            }
            if self.eof() {
                return self.err("the argument list is missing `)`", "close it with `)`");
            }
            args.push(self.expr()?);
            if !self.eat(",") && !self.at(")") {
                return self.err(
                    format!(
                        "arguments must be separated by commas, found {}",
                        self.describe()
                    ),
                    "separate arguments with commas",
                );
            }
        }
    }

    fn primary(&mut self) -> Result<Expr> {
        let tok = match self.peek() {
            Some(tok) => tok.clone(),
            None => {
                return self.err(
                    "expected an expression, found end of file",
                    "complete the expression",
                )
            }
        };
        // Maple's expression-position constructs (draft §2.4, §4.1, §4.3).
        // `@cached query { ... }` — the attribute is two tokens (`@`,
        // `cached`) before `query`.
        if tok.text == "@" && (self.text_n(1) == "query" || self.text_n(1) == "cached") {
            let start = self.bump().span; // `@`
            let attr = self.bump(); // `cached`
            if attr.text != "cached" {
                return self.err_at(
                    attr.span,
                    format!("expected `cached`, found `{}`", attr.text),
                    "the only query attribute is `@cached`",
                );
            }
            let world = if self.is_ident() && self.text_n(1) == "query" {
                Some(self.ident("a world name")?)
            } else {
                None
            };
            if !self.at("query") {
                return self.err(
                    "`@cached` may only prefix a query",
                    "write `@cached query { ... }`",
                );
            }
            self.bump(); // `query`
            let name = if self.is_ident() && self.text_n(1) == "{" {
                Some(self.ident("a query name")?)
            } else {
                None
            };
            let terms = self.query_body()?;
            let end = self.toks[self.at - 1].span.end;
            return Ok(Expr::Query {
                world,
                cached: true,
                name,
                terms,
                span: Span::new(self.source, start.start, end),
            });
        }
        if tok.text == "entity"
            && (self.is_ident_n(1) && matches!(self.text_n(2), "{" | "in")
                || self.text_n(1) == "{"
                || self.text_n(1) == "in")
        {
            let (start, name, worlds, body, end) = self.entity_rest()?;
            return Ok(Expr::Entity {
                name,
                worlds,
                body,
                span: Span::new(self.source, start.start, end),
            });
        }
        if tok.text == "query"
            && (self.text_n(1) == "{" || (self.is_ident_n(1) && self.text_n(2) == "{"))
        {
            let start = self.bump().span;
            let name = if self.is_ident() && self.text_n(1) == "{" {
                Some(self.ident("a query name")?)
            } else {
                None
            };
            let terms = self.query_body()?;
            let end = self.toks[self.at - 1].span.end;
            return Ok(Expr::Query {
                world: None,
                cached: false,
                name,
                terms,
                span: Span::new(self.source, start.start, end),
            });
        }
        match tok.kind {
            TokenKind::Number | TokenKind::StringLiteral | TokenKind::InterpolatedString => {
                let tok = self.bump();
                Ok(Expr::Lit {
                    text: tok.text.to_owned(),
                    span: tok.span,
                })
            }
            TokenKind::Identifier => {
                let tok = self.bump();
                Ok(Expr::Lit {
                    text: tok.text.to_owned(),
                    span: tok.span,
                })
            }
            TokenKind::Symbol => match tok.text {
                "true" | "false" | "nil" => {
                    let tok = self.bump();
                    Ok(Expr::Lit {
                        text: tok.text.to_owned(),
                        span: tok.span,
                    })
                }
                "(" => {
                    let start = self.bump().span;
                    let inner = self.expr()?;
                    let end = self.expect(")", "close the parentheses with `)`")?;
                    Ok(Expr::Paren {
                        inner: Box::new(inner),
                        span: Span::new(self.source, start.start, end.end),
                    })
                }
                "{" => {
                    let start = self.here_span();
                    let (entries, end) = self.table_body()?;
                    Ok(Expr::Table {
                        entries,
                        span: Span::new(self.source, start.start, end),
                    })
                }
                "function" => {
                    let start = self.bump().span;
                    let func = self.func_body()?;
                    let end = self.toks[self.at - 1].span.end;
                    Ok(Expr::Func {
                        func,
                        span: Span::new(self.source, start.start, end),
                    })
                }
                _ => self.err(
                    format!("expected an expression, found `{}`", tok.text),
                    "write a value, a name, or a call here",
                ),
            },
            _ => self.err(
                format!("expected an expression, found `{}`", tok.text),
                "write a value, a name, or a call here",
            ),
        }
    }

    /// A Luau table constructor: `{ k = v, v, [k] = v }` with `,`/`;`
    /// separators (Luau's rule, not Maple's comma rule).
    fn table_body(&mut self) -> Result<(Vec<TableEntry>, usize)> {
        self.expect("{", "open the table with `{`")?;
        let mut entries = Vec::new();
        loop {
            if self.eat(",") || self.eat(";") {
                continue;
            }
            if self.at("}") {
                let end = self.bump().span.end;
                return Ok((entries, end));
            }
            if self.eof() {
                return self.err("the table is missing `}`", "close the table with `}`");
            }
            if self.at("[") {
                self.bump();
                let key = self.expr()?;
                self.expect("]", "close the key index with `]`")?;
                self.expect("=", "write `[key] = value`")?;
                let value = self.expr()?;
                entries.push(TableEntry::Pair { key, value });
            } else if self.is_ident() && self.text_n(1) == "=" {
                let name = self.bump();
                self.bump(); // `=`
                let value = self.expr()?;
                entries.push(TableEntry::Pair {
                    key: Expr::Lit {
                        text: name.text.to_owned(),
                        span: name.span,
                    },
                    value,
                });
            } else {
                let value = self.expr()?;
                entries.push(TableEntry::Value(value));
            }
            if !self.eat(",") && !self.eat(";") && !self.at("}") {
                return self.err(
                    format!(
                        "table entries must be separated by commas, found {}",
                        self.describe()
                    ),
                    "separate table entries with commas",
                );
            }
        }
    }
}

/// True when `expr` may take call sugar or a call suffix (`f(...)`,
/// `a.b(...)`, `(f)(...)`) — Lua's prefix-expression rule. A number or
/// string followed by `{` starts a new statement, not a call.
fn is_prefixexp(expr: &Expr) -> bool {
    match expr {
        Expr::Lit { text, .. } => text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_'),
        Expr::Index { .. }
        | Expr::Call { .. }
        | Expr::Paren { .. }
        | Expr::Func { .. }
        | Expr::Entity { .. }
        | Expr::Query { .. } => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::Diagnostics;

    fn parse_ok(source: &str) -> File {
        parse(Path::new("test.mple"), source).expect(source)
    }

    fn parse_err(source: &str) -> Diagnostics {
        parse(Path::new("test.mple"), source).expect_err(source)
    }

    #[test]
    fn side_marker_and_world_file() {
        let file = parse_ok("@world\n\nworld Main { default = true }\nworld Lobby\n");
        assert!(file.side.is_none());
        match file.body {
            FileBody::World(decls) => {
                assert_eq!(decls.len(), 2);
                assert!(decls[0].default);
                assert!(!decls[1].default);
            }
            other => panic!("expected a world file, got {other:?}"),
        }
    }

    #[test]
    fn side_marker_recognised() {
        let file = parse_ok("@server\ncomponent Health { value: number }\n");
        assert!(matches!(file.side, Some(marker) if marker.side == Side::Server));
    }

    #[test]
    fn schedule_file() {
        let file = parse_ok(
            "@schedule\nschedule Heartbeat {\n\tInput\n\tUpdate\n\tFixedUpdate { dt = 1/60 }\n}\nPreStartup {\n\tfile_a\n}\nenable Input\n",
        );
        match file.body {
            FileBody::Schedule(stmts) => {
                assert_eq!(stmts.len(), 3);
                assert!(matches!(&stmts[0], ScheduleStmt::Schedule { event, phases, .. }
                    if event.value == "Heartbeat" && phases.len() == 3));
                assert!(matches!(&stmts[1], ScheduleStmt::Startup { phase, stems, .. }
                    if phase == "PreStartup" && stems.len() == 1));
                assert!(matches!(&stmts[2], ScheduleStmt::Enable { enable: true, .. }));
            }
            other => panic!("expected a schedule file, got {other:?}"),
        }
    }

    #[test]
    fn declarations_and_comma_rule() {
        let file = parse_ok(
            "component Position { x: number, y: number, z: number }\ncomponent Health: number\ntag Hostile\nstruct Slime {\n\tPosition\n\tVelocity\n}\nrelation ChildOf\n@exclusive relation Targeting\nrelation DealsDamage: number\n",
        );
        match file.body {
            FileBody::Code(items) => assert_eq!(items.len(), 7),
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn single_line_body_without_comma_is_rejected() {
        let errors = parse_err("entity barrel { Health = 50 Position = {} }\n");
        assert_eq!(errors.0[0].code, "MAPLE0102");
        assert!(errors.0[0].message.contains("comma"), "{:?}", errors.0[0].message);
    }

    #[test]
    fn query_terms_no_binary_operators() {
        let errors = parse_err("query bad { Position + Velocity }\n");
        assert_eq!(errors.0[0].code, "MAPLE0102");
    }

    #[test]
    fn invalid_token_is_maple0101() {
        let errors = parse_err("local s = \"oops\n");
        assert_eq!(errors.0[0].code, "MAPLE0101");
    }

    #[test]
    fn hooks_and_observe() {
        let file = parse_ok(
            "on add Health(e, hp)\n\tprint(e, hp)\nend\non construct Entity(e)\nend\non enable Input()\nend\non PreStartup() end\nobserve enter { Health, !Dead }(e, hp)\nend\n",
        );
        match file.body {
            FileBody::Code(items) => assert_eq!(items.len(), 5),
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn for_query_and_events() {
        let file = parse_ok(
            "for e, pos, vel in query { Position, Velocity } do\n\tpos.x += vel.x * dt\nend\nfor e, burn in Lobby query { Burning, !Dead } do\nend\nfor ev in events DamageDealt do\nend\nlocal q = @cached query { Position, Velocity }\n",
        );
        match file.body {
            FileBody::Code(items) => assert_eq!(items.len(), 4),
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn emit_with_audience() {
        let file = parse_ok(
            "emit PlayVfx { pos = p, kind = \"hit\" } to player\nemit PlayVfx { pos = p } to { player1, player2 } except attacker\nLobby.emit(DamageDealt { amount = 25 })\n",
        );
        match file.body {
            FileBody::Code(items) => {
                assert_eq!(items.len(), 3);
                match items[0].as_stmt() {
                    Some(Stmt::Emit { audience, except, .. }) => {
                        assert!(audience.is_some() && except.is_none());
                    }
                    other => panic!("expected emit, got {other:?}"),
                }
                // `Lobby.emit(Event { ... })` is a world-qualified call
                // expression, not the `emit` statement form.
                match items[2].as_stmt() {
                    Some(Stmt::Expr { .. }) => {}
                    other => panic!("expected an expression statement, got {other:?}"),
                }
            }
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn attributes_with_arguments() {
        let file = parse_ok(
            "@linked component Rig: Model\n@collection(\"EnemyNPC\") tag Enemy\n@replicated(all, unreliable) component Position { x: number }\n@remote(client -> server) event AttackRequest { target: EntityId }\n",
        );
        match file.body {
            FileBody::Code(items) => {
                assert_eq!(items.len(), 4);
                let first = &items[0];
                assert_eq!(first.attributes().len(), 1);
                assert_eq!(first.attributes()[0].name.value, "linked");
            }
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn services_and_entity_forms() {
        let file = parse_ok(
            "service Players ReplicatedStorage\nservice {\n\tPlayers,\n}\nentity slime {\n\tPosition = { x = 2, y = 1, z = 8 }\n\tHostile\n}\nentity shopkeeper in Lobby {\n}\nlocal npc = entity in Lobby {\n\tHealth = 50\n}\n",
        );
        match file.body {
            FileBody::Code(items) => assert_eq!(items.len(), 5),
            other => panic!("expected code, got {other:?}"),
        }
    }

    #[test]
    fn luau_passthrough_statements() {
        let file = parse_ok(
            "local function movementSystem(dt: number)\n\tif dt > 0 then\n\t\tlocal x = 1 + 2 * 3\n\t\twhile x < 10 do\n\t\t\tx += 1\n\t\tend\n\tend\nend\nfor i = 1, 10 do\n\tprint(i)\nend\n",
        );
        match file.body {
            FileBody::Code(items) => assert_eq!(items.len(), 2),
            other => panic!("expected code, got {other:?}"),
        }
    }
}
