//! Small helpers for writing Markdown for `MkDocs` (Python-Markdown with `attr_list`).

use std::collections::BTreeSet;

use camino::{Utf8Path, Utf8PathBuf};

/// Escapes the characters Markdown would read as formatting.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '{' | '}'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Inline code, with a longer fence when the text holds backticks.
pub(crate) fn code(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    if longest > 0 {
        format!("{fence} {text} {fence}")
    } else {
        format!("{fence}{text}{fence}")
    }
}

/// A lowercase id made of letters, digits and dashes.
pub(crate) fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// Ids already given on one page, so each new one is unique.
#[derive(Default)]
pub(crate) struct Ids(BTreeSet<String>);

impl Ids {
    pub(crate) fn unique(&mut self, wanted: &str) -> String {
        let base = if wanted.is_empty() {
            "section".to_owned()
        } else {
            wanted.to_owned()
        };
        let mut id = base.clone();
        let mut counter = 2;
        while !self.0.insert(id.clone()) {
            id = format!("{base}-{counter}");
            counter += 1;
        }
        id
    }
}

/// The link from page `from` to page `to`, both relative to the output folder.
pub(crate) fn relative(from: &Utf8Path, to: &Utf8Path) -> String {
    let from_parts: Vec<&str> = from
        .parent()
        .map_or_default(|parent| parent.iter().collect());
    let to_parts: Vec<&str> = to.iter().collect();
    let common = from_parts
        .iter()
        .zip(&to_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut path = Utf8PathBuf::new();
    for _ in common..from_parts.len() {
        path.push("..");
    }
    for part in &to_parts[common..] {
        path.push(part);
    }
    path.into_string()
}

/// The folder `MkDocs` serves a page from, with directory URLs: `a/index.md` at `a/`,
/// `a/b.md` at `a/b/`.
fn served_folder(page: &Utf8Path) -> Utf8PathBuf {
    if page.file_name() == Some("index.md") {
        page.parent()
            .map_or_else(Utf8PathBuf::new, Utf8Path::to_owned)
    } else {
        page.with_extension("")
    }
}

/// The link from page `from` to page `to` as `MkDocs` serves them, for raw HTML, which
/// `MkDocs` does not rewrite.
pub(crate) fn url_relative(from: &Utf8Path, to: &Utf8Path) -> String {
    let link = relative(&served_folder(from).join("index.html"), &served_folder(to));
    if link.is_empty() {
        "./".to_owned()
    } else {
        format!("{link}/")
    }
}

/// A paragraph followed by its `attr_list` class, as `{: .class }`.
pub(crate) fn with_class(paragraph: &str, class: &str) -> String {
    format!("{paragraph}\n{{: .{class} }}\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_links() {
        assert_eq!(
            relative("src/a/index.md".into(), "src/b/index.md".into()),
            "../b/index.md"
        );
        assert_eq!(
            relative("index.md".into(), "docs/decisions/index.md".into()),
            "docs/decisions/index.md"
        );
        assert_eq!(
            relative(
                "docs/decisions/0001-a.md".into(),
                "docs/decisions/0002-b.md".into()
            ),
            "0002-b.md"
        );
    }

    #[test]
    fn links_between_served_pages() {
        assert_eq!(
            url_relative(
                "docs/decisions/0001-a.md".into(),
                "compatibility/features/index.md".into()
            ),
            "../../../compatibility/features/"
        );
        assert_eq!(
            url_relative("src/a/index.md".into(), "src/b/index.md".into()),
            "../b/"
        );
    }

    #[test]
    fn slugs_and_unique_ids() {
        assert_eq!(
            slug("decision {int} is accepted"),
            "decision-int-is-accepted"
        );
        let mut ids = Ids::default();
        assert_eq!(ids.unique("steps"), "steps");
        assert_eq!(ids.unique("steps"), "steps-2");
    }

    #[test]
    fn code_spans_hold_backticks() {
        assert_eq!(code("a"), "`a`");
        assert_eq!(code("a`b"), "`` a`b ``");
    }
}
