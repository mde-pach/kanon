//! The baseline of existing violations, kept the way `PHPStan` keeps its baseline:
//! entries are keyed by rule and file, with a count, so ordinary edits keep it valid.
//! The baseline only shrinks.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;

use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};

use crate::Diagnostic;

/// File name of the baseline, at the project root.
pub const BASELINE_FILE: &str = ".kanon-baseline.json";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Baseline {
    counts: BTreeMap<(String, Utf8PathBuf), u32>,
}

#[derive(Serialize, Deserialize)]
struct File {
    entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    rule: String,
    path: Utf8PathBuf,
    count: u32,
}

#[derive(Debug)]
pub enum BaselineError {
    Io(Utf8PathBuf, io::Error),
    Format(Utf8PathBuf, serde_json::Error),
}

impl fmt::Display for BaselineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(path, error) => write!(f, "{path}: {error}"),
            Self::Format(path, error) => write!(f, "{path}: not a valid baseline: {error}"),
        }
    }
}

impl std::error::Error for BaselineError {}

impl Baseline {
    #[must_use]
    pub fn from_diagnostics(diagnostics: &[Diagnostic]) -> Self {
        let mut counts = BTreeMap::new();
        for diagnostic in diagnostics {
            *counts
                .entry((diagnostic.rule.clone(), diagnostic.path.clone()))
                .or_insert(0) += 1;
        }
        Self { counts }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// Reads the baseline, or returns `None` when the file does not exist.
    pub fn read(path: &Utf8Path) -> Result<Option<Self>, BaselineError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(BaselineError::Io(path.to_owned(), error)),
        };
        let file: File = serde_json::from_str(&text)
            .map_err(|error| BaselineError::Format(path.to_owned(), error))?;
        let counts = file
            .entries
            .into_iter()
            .filter(|entry| entry.count > 0)
            .map(|entry| ((entry.rule, entry.path), entry.count))
            .collect();
        Ok(Some(Self { counts }))
    }

    pub fn write(&self, path: &Utf8Path) -> Result<(), BaselineError> {
        let file = File {
            entries: self
                .counts
                .iter()
                .map(|((rule, path), count)| Entry {
                    rule: rule.clone(),
                    path: path.clone(),
                    count: *count,
                })
                .collect(),
        };
        let mut text = serde_json::to_string_pretty(&file).expect("a baseline always serialises");
        text.push('\n');
        fs::write(path, text).map_err(|error| BaselineError::Io(path.to_owned(), error))
    }

    /// Splits `diagnostics` into the ones the baseline does not cover, and returns them with
    /// the baseline shrunk to what was still found. A baseline never grows here.
    #[must_use]
    pub fn apply(&self, diagnostics: Vec<Diagnostic>) -> (Vec<Diagnostic>, Self) {
        let mut remaining = self.counts.clone();
        let mut used: BTreeMap<(String, Utf8PathBuf), u32> = BTreeMap::new();
        let mut new = Vec::new();
        for diagnostic in diagnostics {
            let key = (diagnostic.rule.clone(), diagnostic.path.clone());
            match remaining.get_mut(&key) {
                Some(count) if *count > 0 => {
                    *count -= 1;
                    *used.entry(key).or_insert(0) += 1;
                }
                _ => new.push(diagnostic),
            }
        }
        (new, Self { counts: used })
    }

    /// The baseline limited to what `other` also holds: used by `kanon baseline` when a
    /// baseline exists, so that rewriting it can only shrink it.
    #[must_use]
    pub fn intersect(&self, other: &Self) -> Self {
        let counts = self
            .counts
            .iter()
            .filter_map(|(key, count)| {
                let other_count = other.counts.get(key)?;
                Some((key.clone(), (*count).min(*other_count)))
            })
            .collect();
        Self { counts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diagnostic(rule: &str, path: &str) -> Diagnostic {
        Diagnostic::new(rule, path, "x")
    }

    #[test]
    fn covers_up_to_the_recorded_count_and_shrinks() {
        let baseline =
            Baseline::from_diagnostics(&[diagnostic("a", "f.py"), diagnostic("a", "f.py")]);
        let (new, shrunk) = baseline.apply(vec![diagnostic("a", "f.py"), diagnostic("b", "f.py")]);
        assert_eq!(new, vec![diagnostic("b", "f.py")]);
        assert_eq!(
            shrunk,
            Baseline::from_diagnostics(&[diagnostic("a", "f.py")])
        );
    }

    #[test]
    fn round_trips_through_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = Utf8PathBuf::from_path_buf(dir.path().join(BASELINE_FILE)).unwrap();
        assert_eq!(Baseline::read(&path).unwrap(), None);
        let baseline = Baseline::from_diagnostics(&[diagnostic("a", "f.py")]);
        baseline.write(&path).unwrap();
        assert_eq!(Baseline::read(&path).unwrap(), Some(baseline));
    }

    #[test]
    fn intersect_never_grows() {
        let old = Baseline::from_diagnostics(&[diagnostic("a", "f.py")]);
        let now = Baseline::from_diagnostics(&[
            diagnostic("a", "f.py"),
            diagnostic("a", "f.py"),
            diagnostic("b", "g.py"),
        ]);
        assert_eq!(now.intersect(&old), old);
    }
}
