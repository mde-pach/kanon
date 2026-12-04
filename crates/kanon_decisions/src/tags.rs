use std::collections::BTreeMap;
use std::fs;

use camino::Utf8PathBuf;
use kanon_configuration::{FileKind, Project};
use kanon_diagnostics::Diagnostic;
use kanon_gherkin::{GherkinDocument, Messages, Tag};
use regex::Regex;

use crate::Record;

/// One `@adr-NNNN` tag in a `.feature` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagUse {
    pub number: u32,
    pub uri: String,
    pub line: u32,
    /// Scenarios the tag applies to (a Feature or Rule tag applies to all of theirs).
    pub scenarios: usize,
}

/// The number in an `@adr-NNNN` tag, or `None` for other tags.
fn decision_number(tag: &str) -> Option<u32> {
    let digits = tag.strip_prefix("@adr-")?;
    (digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

/// Every `@adr-NNNN` tag in the parsed documents.
#[must_use]
pub fn tag_uses(messages: &Messages) -> Vec<TagUse> {
    let mut uses = Vec::new();
    for document in &messages.documents {
        collect(document, &mut uses);
    }
    uses
}

fn collect(document: &GherkinDocument, uses: &mut Vec<TagUse>) {
    let Some(feature) = &document.feature else {
        return;
    };
    let uri = document.uri.clone().unwrap_or_default();
    let mut add = |tags: &[Tag], scenarios: usize| {
        for tag in tags {
            if let Some(number) = decision_number(&tag.name) {
                uses.push(TagUse {
                    number,
                    uri: uri.clone(),
                    line: tag.location.line,
                    scenarios,
                });
            }
        }
    };
    let scenario_count =
        |children: &mut dyn Iterator<Item = &kanon_gherkin::Scenario>| children.count();
    let mut all = 0;
    for child in &feature.children {
        if let Some(scenario) = &child.scenario {
            all += 1;
            add(&scenario.tags, 1);
            for examples in &scenario.examples {
                add(&examples.tags, 1);
            }
        }
        if let Some(rule) = &child.rule {
            let count = scenario_count(
                &mut rule
                    .children
                    .iter()
                    .filter_map(|child| child.scenario.as_ref()),
            );
            all += count;
            add(&rule.tags, count);
            for scenario in rule
                .children
                .iter()
                .filter_map(|child| child.scenario.as_ref())
            {
                add(&scenario.tags, 1);
                for examples in &scenario.examples {
                    add(&examples.tags, 1);
                }
            }
        }
    }
    add(&feature.tags, all);
}

/// Every accepted record is tagged by a scenario, in a project that has scenarios; no tag points at
/// a superseded or missing record. A project without scenarios, such as a library tested only
/// through the projects that use it, has nothing to tag its records with.
#[must_use]
pub fn check_tags(records: &[Record], uses: &[TagUse], has_scenarios: bool) -> Vec<Diagnostic> {
    let by_number: BTreeMap<u32, &Record> = records
        .iter()
        .map(|record| (record.number, record))
        .collect();
    let mut diagnostics = Vec::new();
    for tag in uses {
        match by_number.get(&tag.number) {
            None => diagnostics.push(
                Diagnostic::new(
                    "unknown-decision-tag",
                    tag.uri.as_str(),
                    format!("@adr-{:04} names no recorded decision.", tag.number),
                )
                .at_line(tag.line),
            ),
            Some(record) if record.is_superseded() => diagnostics.push(
                Diagnostic::new(
                    "superseded-decision-tag",
                    tag.uri.as_str(),
                    format!(
                        "@adr-{:04} names a decision that is {}.",
                        tag.number, record.status
                    ),
                )
                .at_line(tag.line),
            ),
            Some(_) => {}
        }
    }
    let accepted = records.iter().filter(|record| !record.is_superseded());
    for record in accepted.filter(|_| has_scenarios) {
        if !uses
            .iter()
            .any(|tag| tag.number == record.number && tag.scenarios > 0)
        {
            diagnostics.push(Diagnostic::new(
                "untagged-decision",
                record.path.clone(),
                format!("No scenario is tagged @adr-{:04}.", record.number),
            ));
        }
    }
    diagnostics
}

/// Source code, step definitions, fixtures and doc comments never name a decision record.
#[must_use]
pub fn check_code(project: &Project) -> Vec<Diagnostic> {
    let pattern = Regex::new(r"(?i)\badr-\d+").expect("valid pattern");
    let mut diagnostics = Vec::new();
    for file in &project.files {
        if !matches!(file.kind, FileKind::Code(_)) {
            continue;
        }
        let Ok(text) = fs::read_to_string(project.root.join(&file.path)) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            if let Some(found) = pattern.find(line) {
                diagnostics.push(
                    Diagnostic::new(
                        "decision-in-code",
                        Utf8PathBuf::from(&file.path),
                        format!(
                            "Code names the decision {}: link it from a scenario's tag instead.",
                            found.as_str().to_uppercase()
                        ),
                    )
                    .at_line(u32::try_from(index + 1).unwrap_or(u32::MAX)),
                );
            }
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;

    fn record(number: u32, status: Status) -> Record {
        Record {
            number,
            path: format!("docs/decisions/{number:04}-x.md").into(),
            title: "X".into(),
            status,
            date: "2026-12-01".into(),
            chosen_option: None,
            body: String::new(),
        }
    }

    fn tag(number: u32) -> TagUse {
        TagUse {
            number,
            uri: "a.feature".into(),
            line: 3,
            scenarios: 1,
        }
    }

    fn rules(diagnostics: &[Diagnostic]) -> Vec<String> {
        diagnostics.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn untagged_superseded_and_unknown() {
        let records = [
            record(1, Status::Accepted),
            record(2, Status::SupersededBy(3)),
            record(3, Status::Accepted),
        ];
        let diagnostics = check_tags(&records, &[tag(2), tag(3), tag(9)], true);
        assert_eq!(
            rules(&diagnostics),
            [
                "a.feature:3: superseded-decision-tag: @adr-0002 names a decision that is superseded by ADR-0003.",
                "a.feature:3: unknown-decision-tag: @adr-0009 names no recorded decision.",
                "docs/decisions/0001-x.md: untagged-decision: No scenario is tagged @adr-0001.",
            ]
        );
    }

    #[test]
    fn a_project_without_scenarios_has_nothing_to_tag() {
        let records = [record(1, Status::Accepted)];
        assert_eq!(
            rules(&check_tags(&records, &[], false)),
            Vec::<String>::new()
        );
        assert_eq!(rules(&check_tags(&records, &[], true)).len(), 1);
    }

    #[test]
    fn only_four_digit_tags_name_decisions() {
        assert_eq!(decision_number("@adr-0004"), Some(4));
        assert_eq!(decision_number("@adr-4"), None);
        assert_eq!(decision_number("@slow"), None);
    }
}
