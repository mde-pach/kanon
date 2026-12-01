use std::collections::BTreeSet;
use std::fs;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{FileKind, Project};
use kanon_decisions::Record;
use kanon_diagnostics::Diagnostic;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use regex::Regex;

/// The hand-written Markdown Kanon includes: the root README, folder READMEs and custom
/// documents. Paths are relative to the project root.
#[must_use]
pub fn documents(project: &Project) -> Vec<Utf8PathBuf> {
    let mut documents = BTreeSet::new();
    if project.root.join("README.md").is_file() {
        documents.insert(Utf8PathBuf::from("README.md"));
    }
    if project.root.join("docs/index.md").is_file() {
        documents.insert(Utf8PathBuf::from("docs/index.md"));
    }
    for file in &project.files {
        if file.kind == FileKind::Readme && file.test.is_none() {
            documents.insert(file.path.clone());
        }
    }
    for folder in &project.configuration.docs.include {
        for entry in ignore::Walk::new(project.root.join(folder)).flatten() {
            let Some(path) = Utf8Path::from_path(entry.path()) else {
                continue;
            };
            if path.extension() == Some("md")
                && let Ok(relative) = path.strip_prefix(&project.root)
            {
                documents.insert(relative.to_owned());
            }
        }
    }
    documents.into_iter().collect()
}

/// Links and `@adr-` references in READMEs and custom documents must resolve.
#[must_use]
pub fn check_links(project: &Project, records: &[Record]) -> Vec<Diagnostic> {
    let reference = Regex::new(r"@adr-(\d{4})\b").expect("valid pattern");
    let mut diagnostics = Vec::new();
    for document in documents(project) {
        let Ok(text) = fs::read_to_string(project.root.join(&document)) else {
            continue;
        };
        let folder = document.parent().unwrap_or(Utf8Path::new("")).to_owned();
        let line_of = |offset: usize| {
            u32::try_from(text[..offset].matches('\n').count() + 1).unwrap_or(u32::MAX)
        };
        let mut in_code_block = false;
        for (event, range) in Parser::new(&text).into_offset_iter() {
            match event {
                Event::Start(Tag::CodeBlock(
                    CodeBlockKind::Fenced(_) | CodeBlockKind::Indented,
                )) => in_code_block = true,
                Event::End(TagEnd::CodeBlock) => in_code_block = false,
                Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                    if let Some(target) = local_target(&dest_url) {
                        let resolved = normalise(&folder.join(target));
                        let exists = resolved
                            .as_ref()
                            .is_some_and(|path| project.root.join(path).exists());
                        if !exists {
                            diagnostics.push(
                                Diagnostic::new(
                                    "broken-link",
                                    document.clone(),
                                    format!("The link {dest_url} points at no file."),
                                )
                                .at_line(line_of(range.start)),
                            );
                        }
                    }
                }
                Event::Text(content) | Event::Code(content) if !in_code_block => {
                    for found in reference.captures_iter(&content) {
                        let number: u32 = found[1].parse().expect("four digits");
                        if !records.iter().any(|record| record.number == number) {
                            diagnostics.push(
                                Diagnostic::new(
                                    "broken-link",
                                    document.clone(),
                                    format!("@adr-{number:04} names no recorded decision."),
                                )
                                .at_line(line_of(range.start)),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }
    diagnostics
}

/// The file part of a relative link, or `None` for a link that leaves the project or stays on the page.
fn local_target(destination: &str) -> Option<&str> {
    if destination.is_empty()
        || destination.starts_with('#')
        || destination.starts_with('/')
        || destination.contains("://")
    {
        return None;
    }
    if destination
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.chars().all(|c| c.is_ascii_alphabetic()))
    {
        return None; // mailto:, tel:, data:
    }
    let path = destination.split(['#', '?']).next().unwrap_or("");
    (!path.is_empty()).then_some(path)
}

/// Removes `.` and `..` parts; `None` when the path climbs above the project root.
pub(crate) fn normalise(path: &Utf8Path) -> Option<Utf8PathBuf> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path {
        match part {
            "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.iter().collect())
}

#[cfg(test)]
mod tests {
    use kanon_configuration::Configuration;

    use super::*;

    #[test]
    fn broken_links_and_references() {
        let dir = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(dir.path().to_owned()).unwrap();
        fs::create_dir_all(root.join("docs/guides")).unwrap();
        fs::write(
            root.join("README.md"),
            "See [the guide](docs/guides/start.md), [gone](docs/missing.md#x), [site](https://example.com) and @adr-0001.\n\n```\n@adr-0009 in a code block\n```\n",
        )
        .unwrap();
        fs::write(
            root.join("docs/guides/start.md"),
            "Back to [home](../../README.md). Tag `@adr-0002`.\n",
        )
        .unwrap();
        let configuration =
            Configuration::parse("[docs]\ninclude = [\"docs/guides\"]\n", "kanon.toml".into())
                .unwrap();
        let project = Project::load(root, configuration);
        let messages: Vec<String> = check_links(&project, &[])
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            messages,
            [
                "README.md:1: broken-link: The link docs/missing.md#x points at no file.",
                "README.md:1: broken-link: @adr-0001 names no recorded decision.",
                "docs/guides/start.md:1: broken-link: @adr-0002 names no recorded decision.",
            ]
        );
    }
}
