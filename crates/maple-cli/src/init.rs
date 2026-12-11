//! `maple init` — scaffold a new Maple project.
//!
//! ```text
//! maple init [dir]
//! ```
//!
//! Writes a `main.mple` starter (schedule + handler, split by
//! `-- ==== FILE:` markers so the schedule file kind resolves) unless one
//! already exists.

use std::path::Path;

const STARTER: &str = "\
-- A Maple project: a schedule file and the handlers it runs.
-- ==== FILE: schedule.mple
@schedule
schedule Heartbeat { Update }

-- ==== FILE: main.mple
on Update()
  -- This handler runs every Heartbeat tick; Maple compiles it into
  -- the scheduler wiring below (readable Luau, one line per source line).
  print(\"hello from Maple\")
end
";

pub fn run(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let main = dir.join("main.mple");
    if main.exists() {
        return Err(format!(
            "{} already exists — refusing to overwrite",
            main.display()
        ));
    }
    std::fs::write(&main, STARTER).map_err(|e| format!("write {}: {e}", main.display()))?;
    println!("maple init: wrote {}", main.display());
    println!("next steps:");
    println!("  maple check main.mple");
    println!("  maple build main.mple -o out");
    Ok(())
}
