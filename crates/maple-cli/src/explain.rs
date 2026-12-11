//! `maple explain <code>`: the catalog entry for one diagnostic code
//! (R1-M3; Mint's `explain` pattern, O-19 copy-and-adapt).
use maple_core::catalog::{self, Certainty};

/// The text `maple explain` prints for `code`.
pub fn text(code: &str) -> Result<String, String> {
    let entry = catalog::entry(code)
        .ok_or_else(|| format!("unknown diagnostic code '{code}'; see docs/maple/SPEC.md section 13"))?;
    let mut out = format!(
        "{} — {}\n\n{}\n\nExample:\n{}\n\nCertainty: {}\n  {}\n",
        entry.code,
        entry.title,
        entry.explanation,
        entry.example,
        entry.certainty.as_str(),
        entry.reason
    );
    if entry.certainty == Certainty::Definite {
        out.push_str(&format!("\nFix: {}", entry.fix));
    } else {
        // Not sure what is wrong, so no instruction: the causes, and the
        // reader decides (Mint's D124 honesty rule).
        out.push_str("\nPossible causes (Maple cannot tell which applies; check each):");
        for cause in &entry.causes {
            out.push_str(&format!("\n  - {cause}"));
        }
    }
    Ok(out)
}

pub fn run(code: &str) -> Result<(), String> {
    println!("{}", text(code)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_definite_code_shows_certainty_reason_and_fix() {
        let text = text("MAPLE0504").unwrap();
        assert!(text.contains("Certainty: definite\n  "), "{text}");
        assert!(text.contains("\nFix: "), "{text}");
        assert!(!text.contains("Possible causes"), "{text}");
    }

    #[test]
    fn an_uncertain_code_shows_causes_and_no_fix() {
        let text = text("MAPLE0511").unwrap();
        assert!(text.contains("Certainty: probable\n  "), "{text}");
        assert!(
            text.contains("Possible causes (Maple cannot tell which applies; check each):\n  - "),
            "{text}"
        );
        assert!(!text.contains("Fix:"), "{text}");
    }

    #[test]
    fn every_catalog_code_explains() {
        for entry in maple_core::catalog::entries() {
            let text = text(&entry.code).unwrap();
            assert!(text.starts_with(&entry.code) && text.contains("Certainty: "));
        }
        assert!(text("NOT-A-CODE").is_err());
    }
}
