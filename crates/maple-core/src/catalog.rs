//! The diagnostic catalog (`data/errors.json`), compiled into the binary.
//! Copied from Mint (MINT_AUDIT: keep; O-19) with Maple's own catalog data.
//!
//! One file is the source for `maple explain`, `docs/maple/ERRORS.md`, and the
//! certainty of every diagnostic (Round 5 M4, D124). A diagnostic takes its
//! certainty from its code's entry here, so a code cannot be reported with a
//! confident fix in one place and as a guess in another.
use crate::invariant::Invariant;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};

/// How sure Mint is about what is wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Certainty {
    /// Maple has established the mistake from what it read. The help says what
    /// makes the diagnostic go away.
    #[default]
    Definite,
    /// The reported condition is real, but its cause is one of several and
    /// Maple cannot tell which; or the check is a heuristic that is usually
    /// right. No fix is offered, only the possible causes.
    Probable,
    /// The reported condition may not be a problem at all.
    Possible,
}

impl Certainty {
    pub fn as_str(self) -> &'static str {
        match self {
            Certainty::Definite => "definite",
            Certainty::Probable => "probable",
            Certainty::Possible => "possible",
        }
    }
}

/// What a tool may do with the fix of a diagnostic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    /// The diagnostic carries an exact edit that can be applied without a
    /// person looking at it. No Maple diagnostic carries one yet.
    MachineApplicable,
    /// There is a fix, written for a person: it may offer alternatives or
    /// leave a choice (a new name, which side) to the author.
    #[default]
    MaybeIncorrect,
    /// No fix is offered.
    None,
}

impl Applicability {
    pub fn as_str(self) -> &'static str {
        match self {
            Applicability::MachineApplicable => "machine_applicable",
            Applicability::MaybeIncorrect => "maybe_incorrect",
            Applicability::None => "none",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
    pub code: String,
    pub title: String,
    pub explanation: String,
    pub certainty: Certainty,
    /// Why the code has this certainty.
    pub reason: String,
    pub applicability: Applicability,
    /// `"runtime"` for a code that the runtime prints in the game's output
    /// (Round 9); empty for a code the compiler reports.
    #[serde(default)]
    pub stage: String,
    /// The fix, present exactly when `certainty` is `Definite`.
    #[serde(default)]
    pub fix: String,
    /// The possible causes, present exactly when `certainty` is not `Definite`.
    #[serde(default)]
    pub causes: Vec<String>,
    pub example: String,
}

fn table() -> &'static (Vec<Entry>, BTreeMap<String, usize>) {
    static TABLE: OnceLock<(Vec<Entry>, BTreeMap<String, usize>)> = OnceLock::new();
    TABLE.get_or_init(|| {
        let entries: Vec<Entry> = serde_json::from_str(include_str!("../data/errors.json"))
            .invariant("bundled diagnostic catalog must be valid");
        let index = entries
            .iter()
            .enumerate()
            .map(|(at, entry)| (entry.code.clone(), at))
            .collect();
        (entries, index)
    })
}

impl Entry {
    /// True for a code the runtime prints while the game runs, in a debug build.
    pub fn is_runtime(&self) -> bool {
        self.stage == "runtime"
    }
}

/// Every entry, in catalog order.
pub fn entries() -> &'static [Entry] {
    &table().0
}

/// The entry for `code`, if the catalog has one.
pub fn entry(code: &str) -> Option<&'static Entry> {
    let (entries, index) = table();
    index.get(code).map(|at| &entries[*at])
}

/// True when `text` starts by telling the reader to do something. Used by the
/// rule test: a possible cause describes the situation; it is not an order.
pub fn is_imperative(text: &str) -> bool {
    const VERBS: &[&str] = &[
        "add",
        "assign",
        "avoid",
        "break",
        "build",
        "call",
        "change",
        "check",
        "choose",
        "combine",
        "correct",
        "declare",
        "define",
        "delete",
        "disable",
        "drop",
        "enable",
        "ensure",
        "extend",
        "fix",
        "give",
        "group",
        "import",
        "initialize",
        "keep",
        "list",
        "make",
        "map",
        "mark",
        "move",
        "name",
        "pass",
        "place",
        "provide",
        "put",
        "remove",
        "rename",
        "replace",
        "restore",
        "run",
        "save",
        "send",
        "separate",
        "set",
        "split",
        "use",
        "wrap",
        "write",
    ];
    let first: String = text
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    VERBS.contains(&first.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_certainty_and_a_reason() {
        assert!(entries().len() >= 18);
        for entry in entries() {
            assert!(
                !entry.reason.trim().is_empty(),
                "{} has no reason",
                entry.code
            );
            assert!(!entry.title.trim().is_empty() && !entry.explanation.trim().is_empty());
        }
    }

    /// D124 (Mint): a fix is offered only when the compiler is sure; otherwise the entry lists
    /// possible causes and gives no instruction.
    #[test]
    fn a_fix_requires_definite_and_anything_else_lists_causes_without_instructions() {
        for entry in entries() {
            let code = &entry.code;
            if entry.certainty == Certainty::Definite {
                assert!(
                    !entry.fix.trim().is_empty(),
                    "{code}: definite without a fix"
                );
                assert!(entry.causes.is_empty(), "{code}: definite with causes");
                assert_ne!(
                    entry.applicability,
                    Applicability::None,
                    "{code}: has a fix but applicability none"
                );
            } else {
                assert!(
                    entry.fix.is_empty(),
                    "{code}: {:?} with a fix",
                    entry.certainty
                );
                assert!(
                    entry.causes.len() >= 2,
                    "{code}: one cause is a diagnosis, not a list of possibilities"
                );
                assert_eq!(
                    entry.applicability,
                    Applicability::None,
                    "{code}: no fix, so nothing is applicable"
                );
                for cause in &entry.causes {
                    assert!(
                        !is_imperative(cause),
                        "{code}: cause reads as an instruction: {cause}"
                    );
                }
            }
            // No diagnostic carries a structured edit, so none may claim that a
            // tool can apply its fix unseen.
            assert_ne!(
                entry.applicability,
                Applicability::MachineApplicable,
                "{code}: machine_applicable needs an edit, and diagnostics carry none"
            );
        }
    }

    /// Maple's catalog is compiler-only: every code is `MAPLE####` and no
    /// code claims a runtime stage yet (the runtime block arrives with the
    /// runtime milestone, if at all).
    #[test]
    fn every_code_is_a_maple_compiler_code() {
        for entry in entries() {
            assert!(
                entry.code.starts_with("MAPLE") && entry.code.len() == 9,
                "{}",
                entry.code
            );
            assert!(entry.code[5..].bytes().all(|b| b.is_ascii_digit()), "{}", entry.code);
            assert!(entry.stage.is_empty(), "{}: stage {}", entry.code, entry.stage);
            assert!(!entry.is_runtime(), "{}", entry.code);
        }
        // The syntax block (D038) and the SPEC §13 semantic block are present.
        assert!(entry("MAPLE0101").is_some() && entry("MAPLE0102").is_some());
        assert!(entry("MAPLE0501").is_some() && entry("MAPLE0515").is_some());
    }

    #[test]
    fn imperative_detection_separates_orders_from_descriptions() {
        for order in [
            "Rename the field.",
            "use a public parent method",
            "`Add` it to the list",
        ] {
            assert!(is_imperative(order), "{order}");
        }
        for description in [
            "the name is misspelled",
            "a syntax mistake at or just before the marked position",
            "`_init` calls a yielding function",
            "every class is already loaded",
        ] {
            assert!(!is_imperative(description), "{description}");
        }
    }
}
