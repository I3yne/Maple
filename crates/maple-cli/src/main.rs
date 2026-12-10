//! `maple` — the Maple command-line tool.
//!
//! R1-M1 ships `--version` and `--help`; the commands of R1-M6 (`build`,
//! `check`, `init`, `map`, `explain`, `doctor`, `watch`) land with their
//! milestones. The shell follows Mint's CLI shape (MINT_AUDIT §2.2 `cli.rs`
//! = adapt), copied milestone by milestone rather than up front (D037).

use std::process::ExitCode;

const HELP: &str = "\
maple — the Maple compiler (.mple -> readable Luau)

Usage: maple <command> [options]

Commands (land with R1-M6 unless noted):
  build     compile a Maple project to Luau
  check     analyze a project and report diagnostics
  init      scaffold a new Maple project
  map       print the generated -> source map
  explain   explain a MAPLE#### diagnostic
  doctor    check the local toolchain
  watch     rebuild on change (if cheap)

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
        Some(other) => {
            eprintln!("maple: unknown command `{other}` (try `maple --help`)");
            ExitCode::from(1)
        }
    }
}
