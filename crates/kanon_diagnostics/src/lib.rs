//! Errors reported by Kanon's checks, and the baseline that records the existing ones.

mod baseline;

use std::fmt;

use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};

pub use baseline::{BASELINE_FILE, Baseline, BaselineError};

/// One violation of a rule, found in one file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Diagnostic {
    /// File the violation is in, relative to the project root, with `/` separators.
    pub path: Utf8PathBuf,
    /// 1-based line, when the violation has one.
    pub line: Option<u32>,
    /// Name of the rule, in kebab-case.
    pub rule: String,
    /// What is wrong, as one sentence.
    pub message: String,
}

impl Diagnostic {
    pub fn new(rule: &str, path: impl Into<Utf8PathBuf>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            line: None,
            rule: rule.to_owned(),
            message: message.into(),
        }
    }

    #[must_use]
    pub fn at_line(mut self, line: u32) -> Self {
        self.line = Some(line);
        self
    }
}

/// `path:line: rule: message`, the form compilers and linters print.
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}: {}", self.path, self.rule, self.message),
            None => write!(f, "{}: {}: {}", self.path, self.rule, self.message),
        }
    }
}

/// Sorts diagnostics by file, line and rule, and drops exact duplicates.
pub fn sort(diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.sort();
    diagnostics.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_with_and_without_line() {
        let with_line = Diagnostic::new(
            "untagged-decision",
            "docs/decisions/0001-a.md",
            "No scenario.",
        )
        .at_line(3);
        assert_eq!(
            with_line.to_string(),
            "docs/decisions/0001-a.md:3: untagged-decision: No scenario."
        );
        let without = Diagnostic::new("broken-link", "README.md", "Bad.");
        assert_eq!(without.to_string(), "README.md: broken-link: Bad.");
    }
}
