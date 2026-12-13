//! Maple compiler core (`maple-core`).
//!
//! The single-world Maple compiler: lexer/parser for `.mple` (SPEC §16),
//! semantic analysis (SPEC §13 diagnostics `MAPLE05xx`), and the Luau emitter
//! (CODEGEN_NOTES.md, O-12 line correspondence). Milestones R1-M2..M4 fill
//! this crate by copying and adapting Mint's `keep`/`adapt` modules
//! (`docs/maple/MINT_AUDIT.md`, O-19: copy, never edit Mint in place).

pub mod analyze;
pub mod codegen;
pub mod ast;
pub mod catalog;
pub mod config;
pub mod diagnostics;
pub mod invariant;
pub mod lexer;
pub mod parser;
pub mod paths;
pub mod render;
pub mod rojo;
pub mod runtime_assets;
pub mod sourcemap;

/// Crate version — the workspace version every `maple --version` reports.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
