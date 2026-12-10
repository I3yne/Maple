//! Lossless lexical input for Maple's contextual skeleton parser.
//!
//! Keywords are not reserved here. Consumers decide whether a word is active
//! from its position, so `obj.match` and `local on = 1` remain ordinary Luau.
use crate::diagnostics::{Diagnostic, Diagnostics, Result, Span};
use crate::invariant::Invariant;
use full_moon::{
    LuaVersion,
    tokenizer::{Lexer, LexerResult, TokenKind},
};
use std::{collections::BTreeSet, path::Path, sync::OnceLock};

#[derive(Clone, Debug)]
pub struct Token<'a> {
    pub text: &'a str,
    pub kind: TokenKind,
    pub span: Span,
    pub trivia: bool,
}

/// Maple's `!` (`without`) query prefix is not a Luau symbol: full_moon's
/// lexer treats a bare `!` as a fatal error. Substitute every `!` with `?`
/// (both one byte, so every offset is preserved) before lexing. Token text
/// still slices the ORIGINAL source, so `!` round-trips into the AST; only
/// the shebang line's `#!` is left alone, because full_moon detects it by
/// the exact two characters.
fn substitute_bang(source: &str) -> std::borrow::Cow<'_, str> {
    if !source.contains('!') {
        return std::borrow::Cow::Borrowed(source);
    }
    let mut bytes = source.as_bytes().to_vec();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'#' && i + 1 < bytes.len() && bytes[i + 1] == b'!' && i <= 1 {
            // shebang: skip to end of line
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'!' {
            bytes[i] = b'?';
        }
        i += 1;
    }
    // The bytes are still valid UTF-8: only ASCII `!` (0x21) was changed.
    std::borrow::Cow::Owned(String::from_utf8(bytes).expect("ASCII substitution"))
}

pub fn tokenize<'a>(path: &Path, source: &'a str) -> Result<Vec<Token<'a>>> {
    let scan = substitute_bang(source);
    let (tokens, errors) = match Lexer::new(&scan, LuaVersion::luau()).collect() {
        LexerResult::Ok(tokens) => (tokens, vec![]),
        LexerResult::Recovered(tokens, errors) => (tokens, errors),
        LexerResult::Fatal(errors) => (vec![], errors),
    };
    if !errors.is_empty() {
        return Err(Diagnostics(
            errors
                .into_iter()
                .map(|error| {
                    let (start, end) = error.range();
                    Diagnostic::error(
                        "MAPLE0101",
                        path,
                        source,
                        Span::new(source, start.bytes(), end.bytes()),
                        format!("invalid token: {}", error.error()),
                        "correct the unterminated string, comment, or invalid character",
                    )
                })
                .collect(),
        ));
    }
    // Line and column are tracked incrementally. `Span::new` recounts them from
    // the start of the file, which made tokenizing quadratic: a 20,000-line
    // file spent minutes here. The values are the same by construction (line =
    // newlines before the token + 1, column = characters since the last
    // newline + 1); `incremental_spans_match_span_new` holds them to it.
    let mut cursor = 0usize;
    let mut line = 1usize;
    let mut column = 1usize;
    let tokens: Vec<Token<'a>> = tokens
        .into_iter()
        .map(|token| {
            let start = token.start_position().bytes().min(source.len());
            let end = token.end_position().bytes().max(start).min(source.len());
            if start >= cursor && source.is_char_boundary(start) && source.is_char_boundary(cursor)
            {
                for ch in source[cursor..start].chars() {
                    if ch == '\n' {
                        line += 1;
                        column = 1;
                    } else {
                        column += 1;
                    }
                }
                cursor = start;
                Token {
                    text: &source[start..end],
                    kind: token.token_kind(),
                    span: Span {
                        start,
                        end,
                        line,
                        column,
                    },
                    trivia: token.token_type().is_trivia(),
                }
            } else {
                // Tokens arrive in order, so this is unreachable in practice;
                // fall back to the definition rather than trust the cursor.
                Token {
                    text: &source[start..end],
                    kind: token.token_kind(),
                    span: Span::new(source, start, end),
                    trivia: token.token_type().is_trivia(),
                }
            }
        })
        .collect();
    check_nesting(path, source, &tokens)?;
    Ok(tokens)
}

/// Deepest bracket/block nesting a source may use.
///
/// The Luau parser and every AST walk after it are recursive, so nesting depth
/// is stack depth: a few hundred nested parentheses overflowed the stack and
/// aborted the process, which no diagnostic can report. Real code does not come
/// near this limit; generated or hostile input gets `MAPLE0004` instead of a
/// crash.
pub const MAX_NESTING: usize = 200;

/// Longest run of tokens inside one expression: no `,`, `;`, `=`, statement
/// keyword or statement boundary in it.
///
/// Nesting is not the only way to build a deep tree: `not not not x`,
/// `a ^ b ^ c`, `1 + 1 + 1` and `f()()()` nest one level per operator without
/// a single bracket. Every one of those needs at least one token per level, so
/// bounding the run bounds the depth. Measured on a debug build, the costliest
/// shape (a unary chain) uses about 32 KB of stack per level, so this limit
/// stays well inside the CLI's 256 MB compiler stack.
pub const MAX_EXPRESSION_TOKENS: usize = 4000;

/// Reject input nested deeper than `MAX_NESTING`, or holding an expression
/// longer than `MAX_EXPRESSION_TOKENS`, before any recursive parser sees it.
///
/// Brackets are counted exactly. Blocks are counted from the Luau keywords
/// that open one (`function`, `if`, `do`, `repeat`) and close one (`end`,
/// `until`); Mint's own block openers (`func`, `on`, ...) are not Luau
/// keywords, so the count is clamped at zero rather than going negative. That
/// can only under-count by the one Mint block a body sits in.
fn check_nesting(path: &Path, source: &str, tokens: &[Token<'_>]) -> Result<()> {
    let mut depth = 0usize;
    let mut run = 0usize;
    let too_deep = |token: &Token<'_>, message: String, fix: &str| -> Result<()> {
        Err(Diagnostic::error("MAPLE0004", path, source, token.span.clone(), message, fix).into())
    };
    // Whether the previous token can end an expression. An identifier right
    // after one is a juxtaposition, which Luau only allows between statements,
    // so it starts a new run. (`f "a" "b"` is the one juxtaposition that is a
    // single expression, and a string is not an identifier.)
    let mut previous_ends_expression = false;
    for token in tokens.iter().filter(|token| !token.trivia) {
        let identifier = token.kind == TokenKind::Identifier;
        if identifier && previous_ends_expression {
            run = 0;
        }
        previous_ends_expression = identifier
            || matches!(
                token.kind,
                TokenKind::Number | TokenKind::StringLiteral | TokenKind::InterpolatedString
            )
            || matches!(
                token.text,
                ")" | "]" | "}" | "end" | "true" | "false" | "nil"
            );
        run += 1;
        match token.text {
            "(" | "[" | "{" | "function" | "if" | "do" | "repeat" => {
                depth += 1;
                if depth > MAX_NESTING {
                    return too_deep(
                        token,
                        format!("nesting is deeper than {MAX_NESTING} levels"),
                        "split the expression or block into smaller named pieces",
                    );
                }
            }
            ")" | "]" | "}" | "end" | "until" => depth = depth.saturating_sub(1),
            _ => {}
        }
        if matches!(
            token.text,
            "," | ";"
                | "="
                | "function"
                | "if"
                | "then"
                | "else"
                | "elseif"
                | "do"
                | "repeat"
                | "end"
                | "until"
                | "local"
                | "return"
                | "for"
                | "while"
                | "break"
                | "continue"
        ) {
            run = 0;
        }
        if run > MAX_EXPRESSION_TOKENS {
            return too_deep(
                token,
                format!("expression is longer than {MAX_EXPRESSION_TOKENS} tokens"),
                "split the expression into smaller named pieces",
            );
        }
    }
    Ok(())
}

/// The generated keyword data is shared with the extension and other tooling.
pub fn is_contextual_keyword(word: &str) -> bool {
    static WORDS: OnceLock<BTreeSet<String>> = OnceLock::new();
    WORDS
        .get_or_init(|| {
            let json: serde_json::Value =
                serde_json::from_str(include_str!("../data/keywords.json"))
                    .invariant("generated keyword data must be valid JSON");
            [
                "headers",
                "declarations",
                "body",
                "order",
                "annotations",
                "reservedPluginAnnotations",
            ]
            .into_iter()
            .filter_map(|key| json.get(key).and_then(|value| value.as_array()))
            .flatten()
            .filter_map(|value| value.as_str())
            .map(str::to_owned)
            .collect()
        })
        .contains(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retains_trivia_and_contextual_identifiers() {
        let source = "--!strict\n@client\nvar name := `on={obj.match}` -- comment\n";
        let tokens = tokenize(Path::new("Test.mple"), source).unwrap();
        assert_eq!(tokens.iter().map(|t| t.text).collect::<String>(), source);
        assert!(tokens.iter().any(|t| t.text == "match" && t.span.line == 3));
        assert!(is_contextual_keyword("component"));
        assert!(!is_contextual_keyword("ordinary"));
        assert!(is_contextual_keyword("observe"));
        assert!(!is_contextual_keyword("extends"));
    }
    #[test]
    fn bang_query_prefix_survives_lexing() {
        // `!Dead` is Maple's `without` prefix; full_moon would reject `!`.
        let source = "for e in query { !Dead, ?Shield } do\nend\n";
        let tokens = tokenize(Path::new("T.mple"), source).unwrap();
        assert!(tokens.iter().any(|t| t.text == "!"));
        assert!(tokens.iter().any(|t| t.text == "?"));
        // The text still comes from the original source.
        let joined: String = tokens.iter().map(|t| t.text).collect();
        assert!(joined.contains("!Dead"));
        // A shebang keeps its `#!`.
        let shebang = "#!/usr/bin/env lua\nlocal x = 1\n";
        let tokens = tokenize(Path::new("T.mple"), shebang).unwrap();
        assert!(tokens.iter().any(|t| t.text.starts_with("#!")));
        // `!` inside a string is untouched and lexes as one string.
        let quoted = "local s = \"a!b\"\n";
        let tokens = tokenize(Path::new("T.mple"), quoted).unwrap();
        assert!(tokens.iter().any(|t| t.text == "\"a!b\""));
    }

    #[test]
    fn reports_unclosed_string() {
        let source = "var x = \"oops\n";
        let errors = tokenize(Path::new("Test.mple"), source).unwrap_err();
        assert_eq!(errors.0[0].code, "MAPLE0101");
        assert_eq!(errors.0[0].span.line, 1);
    }
    #[test]
    fn incremental_spans_match_span_new() {
        // Multi-byte text, tabs, blank lines, a multi-line string and a
        // multi-line comment: everything that moves line or column.
        let source = "-- caf\u{e9} \u{65e5}\u{672c}\n@server\n\tvar naive = \"\u{1F600}\" -- x\n\nlocal s = [[a\nb\u{e9}\nc]] .. `t{1}`\n--[[ long\ncomment ]] local z = 1\n";
        let tokens = tokenize(Path::new("Test.mple"), source).unwrap();
        assert!(tokens.len() > 20);
        for token in &tokens {
            assert_eq!(
                token.span,
                Span::new(source, token.span.start, token.span.end),
                "token {:?}",
                token.text
            );
        }
    }
    #[test]
    fn nesting_at_the_limit_is_accepted_and_one_more_is_mint0004() {
        let nested =
            |depth: usize| format!("local x = {}1{}\n", "(".repeat(depth), ")".repeat(depth));
        assert!(tokenize(Path::new("Test.mple"), &nested(MAX_NESTING)).is_ok());
        let errors = tokenize(Path::new("Test.mple"), &nested(MAX_NESTING + 1)).unwrap_err();
        assert_eq!(errors.0[0].code, "MAPLE0004");
        // The span is the bracket that crossed the limit.
        assert_eq!(
            errors.0[0].span.column,
            "local x = ".len() + MAX_NESTING + 1
        );
        let blocks = format!(
            "{}{}",
            "if a then\n".repeat(MAX_NESTING + 1),
            "end\n".repeat(MAX_NESTING + 1)
        );
        assert_eq!(
            tokenize(Path::new("Test.mple"), &blocks).unwrap_err().0[0].code,
            "MAPLE0004"
        );
    }
    #[test]
    fn long_expressions_are_mint0004_but_long_files_are_not() {
        for chain in [" + 1", " .. s", " ^ 2", "()", ".a", "\"s\""] {
            let source = format!("return x{}\n", chain.repeat(MAX_EXPRESSION_TOKENS));
            let errors = tokenize(Path::new("Test.mple"), &source).unwrap_err();
            assert_eq!(errors.0[0].code, "MAPLE0004", "{chain:?}");
        }
        let unary = format!("return {}x\n", "not ".repeat(MAX_EXPRESSION_TOKENS + 1));
        assert_eq!(
            tokenize(Path::new("Test.mple"), &unary).unwrap_err().0[0].code,
            "MAPLE0004"
        );
        // Statement after statement is not one expression, with or without
        // commas, semicolons or keywords between them.
        for statement in [
            "print(1)\n",
            "f()\n",
            "x.y:z()\n",
            "a = b\n",
            "var hp: number = 1\n",
        ] {
            let source = statement.repeat(MAX_EXPRESSION_TOKENS);
            assert!(
                tokenize(Path::new("Test.mple"), &source).is_ok(),
                "{statement:?}"
            );
        }
    }
}
