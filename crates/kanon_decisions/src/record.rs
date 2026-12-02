use std::collections::BTreeMap;
use std::fmt;
use std::fs;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_diagnostics::Diagnostic;
use regex::Regex;
use serde::Deserialize;

const RULE: &str = "decision-record";

/// The two statuses Kanon accepts out of MADR's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Accepted,
    /// `superseded by ADR-NNNN`, with the number of the record that replaces it.
    SupersededBy(u32),
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Accepted => f.write_str("accepted"),
            Self::SupersededBy(number) => write!(f, "superseded by ADR-{number:04}"),
        }
    }
}

/// A decision record in MADR 4.0 format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub number: u32,
    /// Path relative to the project root.
    pub path: Utf8PathBuf,
    /// The record's first-level heading.
    pub title: String,
    pub status: Status,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// The sentence that starts with "Chosen option:".
    pub chosen_option: Option<String>,
    /// The Markdown after the front matter, as written.
    pub body: String,
}

impl Record {
    #[must_use]
    pub fn is_superseded(&self) -> bool {
        matches!(self.status, Status::SupersededBy(_))
    }

    /// `ADR-0007`, as MADR writes it in `superseded by ADR-0007`.
    #[must_use]
    pub fn label(&self) -> String {
        format!("ADR-{:04}", self.number)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct FrontMatter {
    status: Option<String>,
    date: Option<String>,
}

/// Reads every `NNNN-title.md` record in `folder` (relative to `root`), sorted by number.
/// Problems with a record are returned as diagnostics, and that record is left out.
#[must_use]
pub fn read_records(root: &Utf8Path, folder: &Utf8Path) -> (Vec<Record>, Vec<Diagnostic>) {
    let mut records = Vec::new();
    let mut diagnostics = Vec::new();
    let Ok(entries) = fs::read_dir(root.join(folder)) else {
        return (records, diagnostics);
    };
    let file_name = Regex::new(r"^(\d{4})-[a-z0-9]+(?:-[a-z0-9]+)*\.md$").expect("valid pattern");
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            Utf8Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
        })
        .collect();
    names.sort();
    for name in names {
        let path = folder.join(&name);
        let Some(captures) = file_name.captures(&name) else {
            if name.starts_with(|c: char| c.is_ascii_digit()) {
                diagnostics.push(Diagnostic::new(
                    RULE,
                    path,
                    "A decision record is named NNNN-title-with-dashes.md, in lowercase.",
                ));
            }
            continue;
        };
        let number: u32 = captures[1].parse().expect("four digits");
        match fs::read_to_string(root.join(&path)) {
            Ok(text) => match parse(number, &path, &text) {
                Ok(record) => records.push(record),
                Err(diagnostic) => diagnostics.push(diagnostic),
            },
            Err(error) => diagnostics.push(Diagnostic::new(RULE, path, error.to_string())),
        }
    }
    let mut seen: BTreeMap<u32, &Utf8Path> = BTreeMap::new();
    for record in &records {
        if let Some(first) = seen.insert(record.number, &record.path) {
            diagnostics.push(Diagnostic::new(
                RULE,
                record.path.clone(),
                format!("{} is already used by {first}.", record.label()),
            ));
        }
    }
    for record in &records {
        if let Status::SupersededBy(successor) = record.status {
            let valid = records
                .iter()
                .any(|other| other.number == successor && other.number != record.number);
            if !valid {
                diagnostics.push(
                    Diagnostic::new(
                        RULE,
                        record.path.clone(),
                        format!("The status names ADR-{successor:04}, which is not another recorded decision."),
                    )
                    .at_line(2),
                );
            }
        }
    }
    (records, diagnostics)
}

fn parse(number: u32, path: &Utf8Path, text: &str) -> Result<Record, Diagnostic> {
    let error = |message: &str, line: Option<u32>| {
        let diagnostic = Diagnostic::new(RULE, path, message);
        match line {
            Some(line) => diagnostic.at_line(line),
            None => diagnostic,
        }
    };
    let text = text.replace("\r\n", "\n");
    let Some(rest) = text.strip_prefix("---\n") else {
        return Err(error(
            "A decision record starts with front matter holding its status and date.",
            Some(1),
        ));
    };
    let Some(end) = rest
        .find("\n---\n")
        .map(|index| index + 1)
        .or_else(|| rest.strip_suffix("\n---").map(str::len))
    else {
        return Err(error(
            "The front matter is not closed by a line of three dashes.",
            Some(1),
        ));
    };
    let yaml = &rest[..end];
    let body = rest[end..]
        .strip_prefix("---")
        .unwrap_or("")
        .trim_start_matches('\n')
        .to_owned();
    let front: FrontMatter = serde_saphyr::from_str(yaml)
        .map_err(|e| error(&format!("The front matter is not valid YAML: {e}"), Some(2)))?;
    let status = match front.status.as_deref().map(str::trim) {
        None => return Err(error("The front matter has no status.", Some(1))),
        Some("accepted") => Status::Accepted,
        Some(other) => match parse_superseded(other) {
            Some(successor) => Status::SupersededBy(successor),
            None => {
                return Err(error(
                    &format!(
                        "The status \"{other}\" is not allowed: use accepted, or superseded by ADR-NNNN."
                    ),
                    Some(2),
                ));
            }
        },
    };
    let date = match front.date {
        None => return Err(error("The front matter has no date.", Some(1))),
        Some(date) => date.trim().to_owned(),
    };
    if !is_date(&date) {
        return Err(error(
            &format!("The date \"{date}\" is not written YYYY-MM-DD."),
            Some(3),
        ));
    }
    let Some(title) = body
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(|title| title.trim().to_owned()))
    else {
        return Err(error(
            "A decision record has a first-level heading as its title.",
            None,
        ));
    };
    Ok(Record {
        number,
        path: path.to_owned(),
        title,
        status,
        date,
        chosen_option: chosen_option(&body),
        body,
    })
}

fn parse_superseded(status: &str) -> Option<u32> {
    let digits = status.strip_prefix("superseded by ADR-")?;
    (digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

fn is_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

/// The paragraph under "## Decision Outcome" that starts with "Chosen option:".
fn chosen_option(body: &str) -> Option<String> {
    let outcome = body.split("\n## Decision Outcome").nth(1)?;
    let section = outcome.split("\n## ").next()?;
    let start = section.find("Chosen option:")?;
    let paragraph = section[start..].split("\n\n").next()?;
    Some(paragraph.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = "---\nstatus: accepted\ndate: 2026-12-01\n---\n\n# Every test is a Gherkin scenario\n\n## Context and Problem Statement\n\nWhy?\n\n## Decision Outcome\n\nChosen option: \"Gherkin scenarios only\", because the expectation\nstays readable.\n\n### Consequences\n\n* Good, because x.\n";

    fn record(text: &str) -> Result<Record, Diagnostic> {
        parse(1, "docs/decisions/0001-a.md".into(), text)
    }

    #[test]
    fn reads_a_record() {
        let record = record(RECORD).unwrap();
        assert_eq!(record.title, "Every test is a Gherkin scenario");
        assert_eq!(record.status, Status::Accepted);
        assert_eq!(record.date, "2026-12-01");
        assert_eq!(
            record.chosen_option.as_deref(),
            Some(
                "Chosen option: \"Gherkin scenarios only\", because the expectation stays readable."
            )
        );
    }

    #[test]
    fn reads_a_superseded_status() {
        let text = RECORD.replace("status: accepted", "status: \"superseded by ADR-0008\"");
        assert_eq!(record(&text).unwrap().status, Status::SupersededBy(8));
    }

    #[test]
    fn refuses_other_statuses() {
        let text = RECORD.replace("status: accepted", "status: proposed");
        assert_eq!(
            record(&text).unwrap_err().message,
            "The status \"proposed\" is not allowed: use accepted, or superseded by ADR-NNNN."
        );
    }

    #[test]
    fn requires_a_date() {
        let text = RECORD.replace("date: 2026-12-01\n", "");
        assert_eq!(
            record(&text).unwrap_err().message,
            "The front matter has no date."
        );
    }

    #[test]
    fn reads_kanons_own_records() {
        let root = Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (records, diagnostics) = read_records(&root, "docs/decisions".into());
        assert_eq!(diagnostics, []);
        let files = std::fs::read_dir(root.join("docs/decisions"))
            .unwrap()
            .filter(|entry| {
                entry
                    .as_ref()
                    .is_ok_and(|entry| entry.file_name().to_string_lossy().ends_with(".md"))
            })
            .count();
        assert_eq!(records.len(), files);
        assert!(records.iter().all(|record| record.chosen_option.is_some()));
    }
}
