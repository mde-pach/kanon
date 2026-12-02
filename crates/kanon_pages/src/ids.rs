//! Ids for headings and anchors.

use std::collections::BTreeSet;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
