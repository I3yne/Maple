use maple_core::{codegen, parser};
use std::path::Path;

#[test]
fn emit_golden_01() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("maple/golden/01-schedule");
    let source = std::fs::read_to_string(dir.join("input.mple")).unwrap();
    let file = parser::parse(&dir.join("input.mple"), &source).expect("parse");
    let opts = codegen::EmitOptions {
        display_path: "maple/golden/01-schedule/input.mple".into(),
        runtime_prefix: "../../runtime".into(),
    };
    let result = codegen::emit(&file, &source, &opts).expect("emit");
    std::fs::write(dir.join("../../codegen/real-output/01-schedule.luau"), &result.output).unwrap();
    println!("=== EMITTED ===\n{}", result.output);
}
