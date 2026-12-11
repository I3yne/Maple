//! `maple` — the Maple command-line tool.
//!
//! R1-M1 shipped `--version` and `--help`; R1-M6 adds `build`, `check`,
//! `init`, and `map` alongside the R1-M3 `explain`. `doctor` and `watch`
//! are cut per the plan's cut order (D043). The shell follows Mint's CLI
//! shape (MINT_AUDIT §2.2 `cli.rs` = adapt), copied milestone by
//! milestone rather than up front (D037).

mod build;
mod check;
mod explain;
mod init;
mod map;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "\
maple — the Maple compiler (.mple -> readable Luau)

Usage: maple <command> [options]

Commands:
  build <input.mple> [-o <dir>]   compile to <dir>/maple/{gen,registry,boot-*}.luau
                                  + runtime assets + source map (default -o out)
  check <input.mple>              analyze (MAPLE05xx) + generated-code check
                                  via luau-lsp with Q13 source mapping
  init [dir]                      scaffold main.mple (default: .)
  map <gen.luau.map.json> <line>  print the generated -> source mapping
  explain <code>                  explain a MAPLE#### diagnostic (R1-M3)

Options:
  -V, --version   print version
  -h, --help      print this help
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--version") | Some("-V") => {
            println!("maple {}", maple_core::VERSION);
            ExitCode::SUCCESS
        }
        Some("--help") | Some("-h") | None => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("explain") => {
            let Some(code) = args.next() else {
                eprintln!("usage: maple explain <code>  (e.g. maple explain MAPLE0504)");
                return ExitCode::from(2);
            };
            match explain::run(&code) {
                Ok(()) => ExitCode::SUCCESS,
                Err(message) => {
                    eprintln!("maple: {message}");
                    ExitCode::from(2)
                }
            }
        }
        Some("build") => {
            let rest: Vec<String> = args.collect();
            let mut input: Option<PathBuf> = None;
            let mut out = PathBuf::from("out");
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "-o" | "--out" => {
                        i += 1;
                        let Some(dir) = rest.get(i) else {
                            eprintln!("maple: -o needs a directory");
                            return ExitCode::from(2);
                        };
                        out = PathBuf::from(dir);
                    }
                    flag if flag.starts_with('-') => {
                        eprintln!("maple: unknown flag `{flag}` (try `maple --help`)");
                        return ExitCode::from(2);
                    }
                    positional => {
                        if input.is_some() {
                            eprintln!("maple build: unexpected argument `{positional}`");
                            return ExitCode::from(2);
                        }
                        input = Some(PathBuf::from(positional));
                    }
                }
                i += 1;
            }
            let Some(input) = input else {
                eprintln!("usage: maple build <input.mple> [-o <out-dir>]");
                return ExitCode::from(2);
            };
            finish(build::run(&input, &out))
        }
        Some("check") => {
            let Some(input) = args.next() else {
                eprintln!("usage: maple check <input.mple>");
                return ExitCode::from(2);
            };
            finish(check::run(&PathBuf::from(input)))
        }
        Some("init") => {
            let dir = args.next().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
            finish(init::run(&dir))
        }
        Some("map") => {
            let Some(map_path) = args.next() else {
                eprintln!("usage: maple map <gen.luau.map.json> <line>");
                return ExitCode::from(2);
            };
            let Some(line) = args.next() else {
                eprintln!("usage: maple map <gen.luau.map.json> <line>");
                return ExitCode::from(2);
            };
            let Ok(line) = line.parse::<usize>() else {
                eprintln!("maple: `<line>` must be a number, got `{line}`");
                return ExitCode::from(2);
            };
            finish(map::run(&PathBuf::from(map_path), line))
        }
        Some(other) => {
            eprintln!("maple: unknown command `{other}` (try `maple --help`)");
            ExitCode::from(1)
        }
    }
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("maple: {message}");
            ExitCode::FAILURE
        }
    }
}
