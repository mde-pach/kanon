//! The documentation model: what Kanon writes to `pages.json` after a passing run.
//!
//! It names no documentation tool. Each package renders it with the tools of its own
//! language: `kanon` (Python) with `MkDocs`, `@kanon/vitepress` with `VitePress`.

use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};

/// The whole site.
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct Site {
    /// Version of this format. It changes when the model changes in a way renderers must follow.
    pub format: u32,
    /// When and from what the site was generated.
    pub generated: Generated,
    pub pages: Vec<Page>,
    pub nav: Vec<NavItem>,
}

/// When and from what the site was generated, for the line every page ends with.
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct Generated {
    /// The day the pages were written, `YYYY-MM-DD`.
    pub date: String,
    /// The commit checked out, when the project is a Git repository.
    pub commit: Option<String>,
}

/// The current format version.
pub const FORMAT: u32 = 2;

/// One page.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct Page {
    /// The page's path without extension, relative to the site root: `index`, `docs/guide`,
    /// `src/shop/index`, `docs/decisions/0001-carts-start-empty`. Hand-written pages keep the
    /// path of their source file, so their relative links keep working.
    pub id: String,
    pub title: String,
    pub kind: PageKind,
    /// The file the page mostly comes from, relative to the project root.
    pub source: Option<String>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PageKind {
    /// The project's README, or `docs/index.md`.
    Home,
    /// A custom document, included as written.
    Document,
    /// The landing page of "What it does": the entry points and their Features.
    WhatItDoes,
    /// The landing page of "How it's built": the areas and their Features.
    HowItsBuilt,
    /// A declared entry point.
    EntryPoint,
    /// An area: a folder with code or scenarios, or one that holds areas.
    Area,
    /// One Feature: its rules, how it is tested, and its scenarios.
    Feature,
    /// The scenarios grouped by their tags.
    ByTag,
    /// The landing page of the Code reference.
    CodeReference,
    /// A folder's API.
    CodeFolder,
    /// The step definitions of a folder.
    Steps,
    /// One fixture.
    Fixture,
    /// The list of decision records.
    Decisions,
    /// One decision record.
    Decision,
    /// What the documentation is and where each part comes from.
    About,
}

/// A block of a page, in reading order.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    /// A heading. `toc` is false for headings the page's table of contents leaves out.
    #[schemars(title = "HeadingBlock")]
    Heading {
        level: u8,
        id: String,
        text: Vec<Inline>,
        toc: bool,
    },
    /// One line of facts, shown smaller than the text, its items separated by " · ".
    #[schemars(title = "MetaBlock")]
    Meta { items: Vec<Vec<Inline>> },
    /// Hand-written Markdown (a README, a custom document, a record's body, a doc comment,
    /// a Feature's description), included as written.
    #[schemars(title = "MarkdownBlock")]
    Markdown { text: String },
    /// A short label above a list of steps, such as "Background".
    #[schemars(title = "LabelBlock")]
    Label { text: String },
    /// A paragraph of generated text.
    #[schemars(title = "ParagraphBlock")]
    Paragraph { text: Vec<Inline> },
    /// Steps, one per line.
    #[schemars(title = "StepsBlock")]
    Steps { steps: Vec<StepLine> },
    /// One Examples block of a Scenario Outline: its title, and its table as Gherkin has it.
    #[schemars(title = "ExamplesBlock")]
    Examples {
        title: String,
        header: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    /// A list of pages or places, each with a one-line summary.
    #[schemars(title = "EntriesBlock")]
    Entries { items: Vec<Entry> },
    /// The same as entries, shown as cards, as on the home page.
    #[schemars(title = "CardsBlock")]
    Cards { items: Vec<Entry> },
    /// The fixtures scenarios start from, each with what it is built from nested beneath.
    #[schemars(title = "FixturesBlock")]
    Fixtures { items: Vec<FixtureLine> },
    /// A step definition, in the Steps section.
    #[schemars(title = "DefinitionBlock")]
    Definition {
        id: String,
        keyword: String,
        expression: String,
        meta: Vec<Vec<Inline>>,
        doc: Option<String>,
    },
    /// The code of a step definition or a fixture, without its doc comment, shown collapsed.
    #[schemars(title = "ImplementationBlock")]
    Implementation {
        /// `python` or `typescript`.
        language: String,
        code: String,
    },
    /// The folder's API, rendered by the language's documentation tool.
    #[schemars(title = "ApiBlock")]
    Api { modules: Vec<ApiModule> },
    /// One entry of the decision list.
    #[schemars(title = "DecisionBlock")]
    Decision {
        id: String,
        title: Vec<Inline>,
        meta: Vec<Vec<Inline>>,
        summary: Option<String>,
        superseded: bool,
    },
    /// A list of links, such as the scenarios tagged with a decision.
    #[schemars(title = "LinksBlock")]
    Links { items: Vec<Vec<Inline>> },
}

/// One item of a list of entries or cards.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct Entry {
    pub title: Vec<Inline>,
    /// A sentence the project wrote about it, such as the first one of its README.
    pub summary: Option<String>,
}

/// A fixture in a "How it's tested" list.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct FixtureLine {
    pub name: String,
    /// Its page, or a library's documentation for it.
    pub target: Option<Target>,
    /// The first sentence of its doc comment.
    pub summary: Option<String>,
    /// The library that provides it, such as `pytest`.
    pub library: Option<String>,
    /// The fixtures it is built from.
    pub children: Vec<FixtureLine>,
}

/// A module or file whose doc comments the API section shows.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct ApiModule {
    /// `python` or `typescript`.
    pub language: String,
    /// The Python module (`shop.cart`) or the file, relative to the project root.
    pub name: String,
    /// The file, relative to the project root.
    pub path: String,
}

/// One step of a scenario.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct StepLine {
    /// The keyword as written: `Given`, `And`, `Soit`.
    pub keyword: String,
    pub text: Vec<Inline>,
    /// Its step definition, when it has one.
    pub definition: Option<Target>,
    pub argument: Option<StepArgument>,
}

/// A step's doc string or data table.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StepArgument {
    #[schemars(title = "DocStringArgument")]
    DocString {
        content: String,
        media_type: Option<String>,
    },
    #[schemars(title = "DataTableArgument")]
    DataTable { rows: Vec<Vec<String>> },
}

/// A piece of text in a line.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Inline {
    #[schemars(title = "TextInline")]
    Text { text: String },
    #[schemars(title = "CodeInline")]
    Code { text: String },
    /// A value a step matched, shown emphasised.
    #[schemars(title = "ValueInline")]
    Value { text: String },
    /// A Scenario Outline's `<column>`.
    #[schemars(title = "PlaceholderInline")]
    Placeholder { name: String },
    #[schemars(title = "LinkInline")]
    Link { text: Vec<Inline>, target: Target },
}

/// Where a link goes.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Target {
    /// Another page, or a place on it.
    #[schemars(title = "PageTarget")]
    Page {
        page: String,
        anchor: Option<String>,
    },
    /// A place on the same page.
    #[schemars(title = "AnchorTarget")]
    Anchor { anchor: String },
    /// Another site.
    #[schemars(title = "UrlTarget")]
    Url { url: String },
}

/// The navigation: sections and pages, in order.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
pub struct NavItem {
    pub title: String,
    /// The page it opens, if any; a section without one only groups its children.
    pub page: Option<String>,
    pub children: Vec<NavItem>,
    /// Shown greyed out, as superseded decision records are.
    pub muted: bool,
}

impl Inline {
    pub(crate) fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }

    pub(crate) fn code(text: impl Into<String>) -> Self {
        Self::Code { text: text.into() }
    }

    pub(crate) fn link(text: Vec<Self>, target: Target) -> Self {
        Self::Link { text, target }
    }
}

impl Target {
    pub(crate) fn page(page: impl Into<String>, anchor: Option<String>) -> Self {
        Self::Page {
            page: page.into(),
            anchor,
        }
    }
}

impl NavItem {
    pub(crate) fn page(title: impl Into<String>, page: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            page: Some(page.into()),
            children: Vec::new(),
            muted: false,
        }
    }

    pub(crate) fn section(title: impl Into<String>, children: Vec<Self>) -> Self {
        Self {
            title: title.into(),
            page: None,
            children,
            muted: false,
        }
    }
}

/// Every link in the site whose page or anchor does not exist, as `page: target`. The site
/// Kanon builds has none; the shared features check it on every run.
#[must_use]
pub fn dangling_links(site: &Site) -> Vec<String> {
    let anchors: std::collections::HashMap<&str, std::collections::HashSet<&str>> = site
        .pages
        .iter()
        .map(|page| {
            (
                page.id.as_str(),
                page.blocks.iter().filter_map(Block::id).collect(),
            )
        })
        .collect();
    let mut dangling = Vec::new();
    for page in &site.pages {
        let mut check = |target: &Target| {
            let (on, anchor) = match target {
                Target::Url { .. } => return,
                Target::Anchor { anchor } => (page.id.as_str(), Some(anchor.as_str())),
                Target::Page { page, anchor } => (page.as_str(), anchor.as_deref()),
            };
            let found = anchors
                .get(on)
                .is_some_and(|ids| anchor.is_none_or(|anchor| ids.contains(anchor)));
            if !found {
                dangling.push(format!("{}: {on}#{}", page.id, anchor.unwrap_or("")));
            }
        };
        for block in &page.blocks {
            block.visit_targets(&mut check);
        }
    }
    dangling
}

impl Block {
    /// The anchor the block can be linked at, if any.
    fn id(&self) -> Option<&str> {
        match self {
            Self::Heading { id, .. } | Self::Definition { id, .. } | Self::Decision { id, .. } => {
                Some(id)
            }
            _ => None,
        }
    }

    fn visit_targets(&self, check: &mut impl FnMut(&Target)) {
        let mut lines = |items: &[Vec<Inline>]| {
            for item in items {
                visit_inlines(item, check);
            }
        };
        match self {
            Self::Heading { text, .. } | Self::Paragraph { text } => {
                lines(std::slice::from_ref(text));
            }
            Self::Decision { title, meta, .. } => {
                lines(std::slice::from_ref(title));
                lines(meta);
            }
            Self::Meta { items } | Self::Links { items } | Self::Definition { meta: items, .. } => {
                lines(items);
            }
            Self::Entries { items } | Self::Cards { items } => {
                for item in items {
                    visit_inlines(&item.title, check);
                }
            }
            Self::Fixtures { items } => visit_fixtures(items, check),
            Self::Steps { steps } => visit_steps(steps, check),
            Self::Markdown { .. }
            | Self::Label { .. }
            | Self::Api { .. }
            | Self::Examples { .. }
            | Self::Implementation { .. } => {}
        }
    }
}

fn visit_steps(steps: &[StepLine], check: &mut impl FnMut(&Target)) {
    for step in steps {
        visit_inlines(&step.text, check);
        if let Some(definition) = &step.definition {
            check(definition);
        }
    }
}

fn visit_fixtures(items: &[FixtureLine], check: &mut impl FnMut(&Target)) {
    for item in items {
        if let Some(target) = &item.target {
            check(target);
        }
        visit_fixtures(&item.children, check);
    }
}

fn visit_inlines(inlines: &[Inline], check: &mut impl FnMut(&Target)) {
    for inline in inlines {
        if let Inline::Link { text, target } = inline {
            check(target);
            visit_inlines(text, check);
        }
    }
}

/// The model's JSON Schema, from which each package generates its own types for the model.
#[must_use]
pub fn schema() -> String {
    let mut text =
        serde_json::to_string_pretty(&schema_for!(Site)).expect("a schema always serialises");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The schema committed in `schema/pages.schema.json` is the one these types give.
    /// `KANON_UPDATE_SCHEMA=1 cargo test` rewrites it.
    #[test]
    fn the_committed_schema_matches_the_model() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../schema/pages.schema.json"
        );
        if std::env::var_os("KANON_UPDATE_SCHEMA").is_some() {
            std::fs::write(path, schema()).unwrap();
        }
        let committed = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            committed == schema(),
            "schema/pages.schema.json is out of date: run KANON_UPDATE_SCHEMA=1 cargo test"
        );
    }
}
