//! Builds the documentation model from the project's files and a passing run: Home, custom
//! documents, Reference (entry points and the Code reference), and Decisions.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::io;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{EntryPoint, Folder, Language, Level, Project};
use kanon_decisions::{Record, Status};
use kanon_gherkin::{
    Feature, GherkinDocument, Pickle, PickleStep, PickleStepArgument, Scenario, Step,
    StepDefinition, TestStep,
};
use kanon_imports::ImportGraph;

use crate::ids::{Ids, slug};
use crate::links;
use crate::model::{
    ApiModule, Block, FORMAT, Inline, NavItem, Page, PageKind, Site, StepArgument, StepLine, Target,
};
use crate::run::{FixtureInfo, Run, StepInfo};

#[derive(Debug)]
pub enum PagesError {
    /// Pages come only from a run in which every scenario passed.
    RunNotPassed,
    Io(Utf8PathBuf, io::Error),
}

impl fmt::Display for PagesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RunNotPassed => {
                f.write_str("pages are written only after a run in which every scenario passed")
            }
            Self::Io(path, error) => write!(f, "{path}: {error}"),
        }
    }
}

impl std::error::Error for PagesError {}

/// The file the model is written to, in the configured output folder.
pub const PAGES_FILE: &str = "pages.json";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    EntryPoint(&'a EntryPoint),
    Folder,
}

struct PageInfo<'a> {
    folder: Utf8PathBuf,
    id: String,
    title: String,
    kind: Kind<'a>,
}

struct Context<'a> {
    project: &'a Project,
    run: &'a Run,
    records: &'a [Record],
    folders: BTreeMap<Utf8PathBuf, Folder>,
    edges: BTreeMap<Utf8PathBuf, BTreeSet<Utf8PathBuf>>,
    pages: Vec<PageInfo<'a>>,
    test_steps: HashMap<&'a str, &'a TestStep>,
    step_definitions: HashMap<&'a str, &'a StepDefinition>,
    step_infos: HashMap<&'a str, &'a StepInfo>,
}

/// Builds the site from a passing run.
pub fn build(
    project: &Project,
    records: &[Record],
    graph: &ImportGraph,
    run: &Run,
) -> Result<Site, PagesError> {
    if !run.passed() {
        return Err(PagesError::RunNotPassed);
    }
    let ran: BTreeSet<&str> = run
        .messages
        .documents
        .iter()
        .filter_map(|document| document.uri.as_deref())
        .collect();
    // Only the scenarios that ran are shown: a page never shows a scenario no run checked.
    let mut folders = project.folders();
    for folder in folders.values_mut() {
        folder.features.retain(|uri| ran.contains(uri.as_str()));
    }
    let mut pages = Vec::new();
    for entry in &project.configuration.entry_points {
        pages.push(PageInfo {
            folder: entry.path.clone(),
            id: format!("{}/index", entry.path),
            title: entry.name.clone(),
            kind: Kind::EntryPoint(entry),
        });
    }
    for (path, folder) in &folders {
        let is_entry = project.entry_point(path).is_some();
        if is_entry || (folder.code.is_empty() && folder.features.is_empty()) {
            continue;
        }
        pages.push(PageInfo {
            folder: path.clone(),
            id: format!("{path}/index"),
            title: folder_title(project, folder),
            kind: Kind::Folder,
        });
    }
    let context = Context {
        project,
        run,
        records,
        edges: graph.folder_edges(project),
        folders,
        pages,
        test_steps: run
            .messages
            .test_cases
            .iter()
            .flat_map(|case| &case.test_steps)
            .filter_map(|step| Some((step.pickle_step_id.as_deref()?, step)))
            .collect(),
        step_definitions: run
            .messages
            .step_definitions
            .iter()
            .map(|definition| (definition.id.as_str(), definition))
            .collect(),
        step_infos: run
            .steps
            .iter()
            .map(|info| (info.step_definition_id.as_str(), info))
            .collect(),
    };
    let mut site = Site {
        format: FORMAT,
        pages: Vec::new(),
        nav: Vec::new(),
    };
    site.pages.push(context.home()?);
    for document in custom_documents(project) {
        site.pages.push(context.document(&document)?);
    }
    for page in &context.pages {
        site.pages.push(context.code_page(page));
    }
    if !records.is_empty() {
        site.pages.push(context.decisions_index());
        for record in records {
            site.pages.push(context.record_page(record));
        }
    }
    site.nav = context.nav(&site);
    // Every link the model holds leads somewhere: a dangling one is a bug in Kanon.
    debug_assert!(
        crate::model::dangling_links(&site).is_empty(),
        "dangling links: {:?}",
        crate::model::dangling_links(&site)
    );
    Ok(site)
}

/// Writes the model to `<output>/pages.json`.
pub fn write(project: &Project, site: &Site) -> Result<Utf8PathBuf, PagesError> {
    let folder = project.root.join(&project.configuration.docs.output);
    fs::create_dir_all(&folder).map_err(|error| PagesError::Io(folder.clone(), error))?;
    let path = folder.join(PAGES_FILE);
    let mut text = serde_json::to_string_pretty(site).expect("the model always serialises");
    text.push('\n');
    fs::write(&path, text).map_err(|error| PagesError::Io(path.clone(), error))?;
    Ok(path)
}

fn read(project: &Project, path: &Utf8Path) -> Result<String, PagesError> {
    fs::read_to_string(project.root.join(path))
        .map_err(|error| PagesError::Io(path.to_owned(), error))
}

fn custom_documents(project: &Project) -> Vec<Utf8PathBuf> {
    let decisions = &project.configuration.decisions;
    links::documents(project)
        .into_iter()
        .filter(|document| {
            project
                .configuration
                .docs
                .include
                .iter()
                .any(|folder| document.starts_with(folder))
                && document != "docs/index.md"
                // Decision records have their own pages.
                && !document.starts_with(decisions)
        })
        .collect()
}

/// A Markdown file's first-level heading, and the rest of it.
fn split_title(text: &str) -> (Option<String>, String) {
    let mut lines = text.lines();
    for line in lines.by_ref() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix("# ") {
            let rest: Vec<&str> = lines.collect();
            return (
                Some(title.trim().to_owned()),
                rest.join("\n").trim().to_owned(),
            );
        }
        break;
    }
    (None, text.trim().to_owned())
}

fn folder_title(project: &Project, folder: &Folder) -> String {
    folder
        .readme
        .as_ref()
        .and_then(|readme| fs::read_to_string(project.root.join(readme)).ok())
        .and_then(|text| split_title(&text).0)
        .unwrap_or_else(|| {
            folder
                .path
                .file_name()
                .unwrap_or(folder.path.as_str())
                .to_owned()
        })
}

fn without_extension(path: &Utf8Path) -> String {
    path.with_extension("").into_string()
}

fn record_id(project: &Project, record: &Record) -> String {
    let stem = record.path.file_stem().unwrap_or("record");
    format!("{}/{stem}", project.configuration.decisions)
}

fn decisions_id(project: &Project) -> String {
    format!("{}/index", project.configuration.decisions)
}

fn record_heading(record: &Record) -> String {
    format!("{:04} {}", record.number, record.title)
}

fn meta(items: Vec<Vec<Inline>>) -> Block {
    Block::Meta { items }
}

fn heading(level: u8, id: impl Into<String>, text: Vec<Inline>, toc: bool) -> Block {
    Block::Heading {
        level,
        id: id.into(),
        text,
        toc,
    }
}

/// A step's text, with the values it matched marked.
fn with_values(text: &str, arguments: &[(usize, String)]) -> Vec<Inline> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut position = 0;
    let mut sorted: Vec<&(usize, String)> = arguments.iter().collect();
    sorted.sort_by_key(|(start, _)| *start);
    for (start, value) in sorted {
        let length = value.chars().count();
        let found: String = chars.iter().skip(*start).take(length).collect();
        if *start < position || found != *value {
            continue;
        }
        if *start > position {
            out.push(Inline::text(
                chars[position..*start].iter().collect::<String>(),
            ));
        }
        out.push(Inline::Value {
            text: value.clone(),
        });
        position = start + length;
    }
    if position < chars.len() {
        out.push(Inline::text(chars[position..].iter().collect::<String>()));
    }
    out
}

/// An outline step's text, with its `<column>` placeholders marked.
fn with_placeholders(text: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        let Some(length) = rest[start + 1..].find('>') else {
            break;
        };
        let name = &rest[start + 1..start + 1 + length];
        if name.is_empty() || name.contains('<') {
            break;
        }
        if start > 0 {
            out.push(Inline::text(&rest[..start]));
        }
        out.push(Inline::Placeholder {
            name: name.to_owned(),
        });
        rest = &rest[start + 2 + length..];
    }
    if !rest.is_empty() {
        out.push(Inline::text(rest));
    }
    out
}

fn arguments(test_step: Option<&TestStep>) -> Vec<(usize, String)> {
    test_step
        .and_then(|step| step.step_match_arguments_lists.as_ref())
        .and_then(|lists| lists.first())
        .map_or_else(Vec::new, |list| {
            list.step_match_arguments
                .iter()
                .filter_map(|argument| {
                    Some((
                        argument.group.start? as usize,
                        argument.group.value.clone()?,
                    ))
                })
                .collect()
        })
}

fn step_argument(step: &Step) -> Option<StepArgument> {
    if let Some(doc_string) = &step.doc_string {
        return Some(StepArgument::DocString {
            content: doc_string.content.clone(),
            media_type: doc_string.media_type.clone(),
        });
    }
    step.data_table
        .as_ref()
        .map(|table| StepArgument::DataTable {
            rows: table
                .rows
                .iter()
                .map(|row| row.cells.iter().map(|cell| cell.value.clone()).collect())
                .collect(),
        })
}

fn pickle_argument(argument: Option<&PickleStepArgument>) -> Option<StepArgument> {
    let argument = argument?;
    if let Some(doc_string) = &argument.doc_string {
        return Some(StepArgument::DocString {
            content: doc_string.content.clone(),
            media_type: doc_string.media_type.clone(),
        });
    }
    argument
        .data_table
        .as_ref()
        .map(|table| StepArgument::DataTable {
            rows: table
                .rows
                .iter()
                .map(|row| row.cells.iter().map(|cell| cell.value.clone()).collect())
                .collect(),
        })
}

/// A path shown relative to the page's folder, when it is inside it.
fn local_path(folder: &Utf8Path, path: &str) -> String {
    Utf8Path::new(path)
        .strip_prefix(folder)
        .map_or_else(|_| path.to_owned(), ToString::to_string)
}

/// What a page shows in its Steps and Fixtures sections, in order of first use.
#[derive(Default)]
struct Used {
    steps: Vec<String>,
    anchors: HashMap<String, String>,
    ids: Ids,
}

impl Used {
    fn anchor(&mut self, definition: &StepDefinition) -> String {
        if let Some(anchor) = self.anchors.get(&definition.id) {
            return anchor.clone();
        }
        let anchor = self
            .ids
            .unique(&format!("step-{}", slug(&definition.pattern.source)));
        self.anchors.insert(definition.id.clone(), anchor.clone());
        self.steps.push(definition.id.clone());
        anchor
    }
}

impl<'a> Context<'a> {
    fn home(&self) -> Result<Page, PagesError> {
        let index = Utf8Path::new("docs/index.md");
        let path = if self.project.root.join(index).is_file() {
            index
        } else {
            Utf8Path::new("README.md")
        };
        let text = if self.project.root.join(path).is_file() {
            read(self.project, path)?
        } else {
            String::new()
        };
        Ok(Page {
            id: "index".into(),
            title: split_title(&text).0.unwrap_or_else(|| "Home".into()),
            kind: PageKind::Home,
            blocks: vec![Block::Markdown { text }],
        })
    }

    fn document(&self, path: &Utf8Path) -> Result<Page, PagesError> {
        let text = read(self.project, path)?;
        Ok(Page {
            id: without_extension(path),
            title: split_title(&text)
                .0
                .unwrap_or_else(|| path.file_stem().unwrap_or(path.as_str()).to_owned()),
            kind: PageKind::Document,
            blocks: vec![Block::Markdown { text }],
        })
    }

    fn page_of(&self, folder: &Utf8Path) -> Option<&PageInfo<'a>> {
        self.pages.iter().find(|page| page.folder == folder)
    }

    fn page_link(&self, folder: &Utf8Path) -> Vec<Inline> {
        match self.page_of(folder) {
            Some(page) => vec![Inline::link(
                vec![Inline::text(&page.title)],
                Target::page(&page.id, None),
            )],
            None => vec![Inline::code(format!("{folder}/"))],
        }
    }

    fn record_link(&self, number: u32) -> Vec<Inline> {
        match self.records.iter().find(|record| record.number == number) {
            Some(record) => vec![Inline::link(
                vec![Inline::text(record.label())],
                Target::page(record_id(self.project, record), None),
            )],
            None => vec![Inline::text(format!("ADR-{number:04}"))],
        }
    }

    fn level_name(page: &PageInfo<'_>, level: Option<Level>) -> &'static str {
        match (page.kind, level) {
            (Kind::EntryPoint(_), _) => "functional",
            (Kind::Folder, Some(level)) => level.folder_name(),
            (Kind::Folder, None) => "",
        }
    }

    fn feature_level(&self, uri: &str) -> Option<Level> {
        self.project
            .files
            .iter()
            .find(|file| file.path == uri)
            .and_then(|file| file.test.as_ref())
            .and_then(|test| test.level)
    }

    fn code_page(&self, page: &PageInfo<'_>) -> Page {
        let folder = self.folders.get(&page.folder).cloned().unwrap_or_default();
        let line = self.meta_line(page);
        let mut blocks = if line.is_empty() {
            Vec::new()
        } else {
            vec![meta(line)]
        };
        let introduction = match &folder.readme {
            Some(readme) => fs::read_to_string(self.project.root.join(readme))
                .map_or_default(|text| split_title(&text).1),
            None => {
                kanon_imports::folder_doc_comment(self.project, &page.folder).unwrap_or_default()
            }
        };
        if !introduction.is_empty() {
            blocks.push(Block::Markdown { text: introduction });
        }
        let mut used = Used::default();
        let mut ids = Ids::default();
        for reserved in ["steps", "fixtures", "api"] {
            ids.unique(reserved);
        }
        for uri in &folder.features {
            if let Some(document) = self.run.messages.document(uri.as_str()) {
                self.feature_section(&mut blocks, page, document, &mut ids, &mut used);
            }
        }
        self.steps_section(&mut blocks, page, &mut used);
        self.api_section(&mut blocks, &folder);
        Page {
            id: page.id.clone(),
            title: page.title.clone(),
            kind: match page.kind {
                Kind::EntryPoint(_) => PageKind::EntryPoint,
                Kind::Folder => PageKind::Folder,
            },
            blocks,
        }
    }

    fn meta_line(&self, page: &PageInfo<'_>) -> Vec<Vec<Inline>> {
        // The project's root has no path worth showing.
        let mut items = if page.folder.as_str().is_empty() || page.folder == "." {
            Vec::new()
        } else {
            vec![vec![Inline::code(format!("{}/", page.folder))]]
        };
        let join = |links: Vec<Vec<Inline>>, label: &str| {
            let mut item = vec![Inline::text(format!("{label} "))];
            for (index, link) in links.into_iter().enumerate() {
                if index > 0 {
                    item.push(Inline::text(", "));
                }
                item.extend(link);
            }
            item
        };
        let reaches: Vec<Vec<Inline>> = self
            .edges
            .get(&page.folder)
            .into_iter()
            .flatten()
            .map(|target| self.page_link(target))
            .collect();
        if !reaches.is_empty() {
            items.push(join(reaches, "reaches"));
        }
        let reached_from: Vec<Vec<Inline>> = self
            .edges
            .iter()
            .filter(|(_, targets)| targets.contains(&page.folder))
            .map(|(source, _)| self.page_link(source))
            .collect();
        if !reached_from.is_empty() {
            items.push(join(reached_from, "reached from"));
        }
        if let Kind::EntryPoint(EntryPoint {
            interface_docs: Some(docs),
            ..
        }) = page.kind
        {
            let is_link = docs.starts_with("http://")
                || docs.starts_with("https://")
                || docs.starts_with('/');
            items.push(vec![if is_link {
                Inline::link(vec![Inline::text(docs)], Target::Url { url: docs.clone() })
            } else {
                Inline::code(docs)
            }]);
        }
        items
    }

    fn feature_section(
        &self,
        blocks: &mut Vec<Block>,
        page: &PageInfo<'_>,
        document: &GherkinDocument,
        ids: &mut Ids,
        used: &mut Used,
    ) {
        let Some(feature) = &document.feature else {
            return;
        };
        let uri = document.uri.clone().unwrap_or_default();
        let stem = Utf8Path::new(&uri)
            .file_stem()
            .unwrap_or("feature")
            .to_owned();
        let id = ids.unique(&slug(&stem));
        blocks.push(heading(2, id, vec![Inline::text(&feature.name)], true));
        let mut items = Vec::new();
        let level = Self::level_name(page, self.feature_level(&uri));
        if matches!(page.kind, Kind::Folder) && !level.is_empty() {
            items.push(vec![Inline::text(level)]);
        }
        items.push(vec![Inline::code(
            Utf8Path::new(&uri).file_name().unwrap_or(&uri),
        )]);
        for tag in &feature.tags {
            if let Some(number) = tag
                .name
                .strip_prefix("@adr-")
                .and_then(|digits| digits.parse::<u32>().ok())
            {
                items.push(self.record_link(number));
            }
        }
        blocks.push(meta(items));
        let description = feature.description.trim();
        if !description.is_empty() {
            blocks.push(Block::Markdown {
                text: dedent(description),
            });
        }
        self.feature_children(blocks, feature, ids, used);
    }

    fn feature_children(
        &self,
        blocks: &mut Vec<Block>,
        feature: &Feature,
        ids: &mut Ids,
        used: &mut Used,
    ) {
        for child in &feature.children {
            if let Some(background) = &child.background {
                self.background(blocks, &background.keyword, &background.steps, used);
            }
            if let Some(scenario) = &child.scenario {
                self.scenario(blocks, scenario, 3, ids, used);
            }
            if let Some(rule) = &child.rule {
                let id = ids.unique(&format!("rule-{}", slug(&rule.name)));
                blocks.push(heading(
                    3,
                    id,
                    vec![Inline::text(format!("{}: {}", rule.keyword, rule.name))],
                    true,
                ));
                let description = rule.description.trim();
                if !description.is_empty() {
                    blocks.push(Block::Markdown {
                        text: dedent(description),
                    });
                }
                for rule_child in &rule.children {
                    if let Some(background) = &rule_child.background {
                        self.background(blocks, &background.keyword, &background.steps, used);
                    }
                    if let Some(scenario) = &rule_child.scenario {
                        self.scenario(blocks, scenario, 4, ids, used);
                    }
                }
            }
        }
    }

    fn background(&self, blocks: &mut Vec<Block>, keyword: &str, steps: &[Step], used: &mut Used) {
        blocks.push(Block::Label {
            text: keyword.to_owned(),
        });
        let lines = steps
            .iter()
            .map(|step| {
                let pickle_step = self
                    .run
                    .messages
                    .pickles
                    .iter()
                    .flat_map(|pickle| &pickle.steps)
                    .find(|candidate| candidate.ast_node_ids.first() == Some(&step.id));
                self.step_line(step, pickle_step, false, used)
            })
            .collect();
        blocks.push(Block::Steps { steps: lines });
    }

    fn pickles_of(&self, scenario: &Scenario) -> Vec<&'a Pickle> {
        self.run
            .messages
            .pickles
            .iter()
            .filter(|pickle| pickle.ast_node_ids.first() == Some(&scenario.id))
            .collect()
    }

    fn scenario(
        &self,
        blocks: &mut Vec<Block>,
        scenario: &Scenario,
        level: u8,
        ids: &mut Ids,
        used: &mut Used,
    ) {
        let id = ids.unique(&slug(&scenario.name));
        // Scenarios stay out of the table of contents: it lists Features and Rules.
        blocks.push(heading(
            level,
            id,
            vec![Inline::text(&scenario.name)],
            false,
        ));
        let description = scenario.description.trim();
        if !description.is_empty() {
            blocks.push(Block::Markdown {
                text: dedent(description),
            });
        }
        let pickles = self.pickles_of(scenario);
        let own_step = |pickle_step: &PickleStep| {
            scenario
                .steps
                .iter()
                .find(|step| pickle_step.ast_node_ids.first() == Some(&step.id))
        };
        if scenario.examples.is_empty() {
            let lines = pickles.first().map_or_default(|pickle| {
                pickle
                    .steps
                    .iter()
                    .filter_map(|pickle_step| {
                        Some(self.step_line(own_step(pickle_step)?, Some(pickle_step), false, used))
                    })
                    .collect()
            });
            blocks.push(Block::Steps { steps: lines });
            return;
        }
        let lines = scenario
            .steps
            .iter()
            .map(|step| {
                let pickle_step = pickles.first().and_then(|pickle| {
                    pickle
                        .steps
                        .iter()
                        .find(|candidate| candidate.ast_node_ids.first() == Some(&step.id))
                });
                self.step_line(step, pickle_step, true, used)
            })
            .collect();
        blocks.push(Block::Steps { steps: lines });
        for examples in &scenario.examples {
            let title = if examples.name.is_empty() {
                examples.keyword.clone()
            } else {
                format!("{}: {}", examples.keyword, examples.name)
            };
            let rows = examples
                .table_body
                .iter()
                .filter_map(|row| {
                    let pickle = pickles
                        .iter()
                        .find(|pickle| pickle.ast_node_ids.get(1) == Some(&row.id))?;
                    Some(
                        pickle
                            .steps
                            .iter()
                            .filter_map(|pickle_step| {
                                Some(self.step_line(
                                    own_step(pickle_step)?,
                                    Some(pickle_step),
                                    false,
                                    used,
                                ))
                            })
                            .collect(),
                    )
                })
                .collect();
            blocks.push(Block::Examples { title, rows });
        }
    }

    /// One step: its keyword, its text with the matched values, and its definition's anchor.
    fn step_line(
        &self,
        step: &Step,
        pickle_step: Option<&PickleStep>,
        outline: bool,
        used: &mut Used,
    ) -> StepLine {
        let test_step = pickle_step
            .and_then(|pickle_step| self.test_steps.get(pickle_step.id.as_str()).copied());
        let (text, argument) = if outline {
            (with_placeholders(&step.text), step_argument(step))
        } else {
            let text =
                pickle_step.map_or(step.text.as_str(), |pickle_step| pickle_step.text.as_str());
            let argument = match pickle_step {
                Some(pickle_step) => pickle_argument(pickle_step.argument.as_ref()),
                None => step_argument(step),
            };
            (with_values(text, &arguments(test_step)), argument)
        };
        let definition = test_step
            .and_then(|test_step| test_step.step_definition_ids.as_ref())
            .and_then(|ids| ids.first())
            .and_then(|id| self.step_definitions.get(id.as_str()).copied())
            .map(|definition| used.anchor(definition));
        StepLine {
            keyword: step.keyword.trim().to_owned(),
            text,
            definition,
            argument,
        }
    }

    fn fixture(&self, name: &str, folder: &Utf8Path) -> Option<&'a FixtureInfo> {
        let tests = folder.join(&self.project.configuration.tests);
        let named = || {
            self.run
                .fixtures
                .iter()
                .filter(move |fixture| fixture.name == name)
        };
        named()
            .find(|fixture| {
                fixture
                    .path
                    .as_ref()
                    .is_some_and(|path| path.starts_with(&tests))
            })
            .or_else(|| named().next())
    }

    fn steps_section(&self, blocks: &mut Vec<Block>, page: &PageInfo<'_>, used: &mut Used) {
        if used.steps.is_empty() {
            return;
        }
        let mut fixtures: Vec<String> = Vec::new();
        let mut users: HashMap<String, Vec<String>> = HashMap::new();
        blocks.push(heading(2, "steps", vec![Inline::text("Steps")], true));
        for id in used.steps.clone() {
            let Some(definition) = self.step_definitions.get(id.as_str()) else {
                continue;
            };
            let info = self.step_infos.get(id.as_str());
            let anchor = used.anchors[&id].clone();
            let mut items = Vec::new();
            if let Some(uri) = &definition.source_reference.uri {
                let line = definition
                    .source_reference
                    .location
                    .map(|location| location.line);
                let place = local_path(&page.folder, uri);
                items.push(vec![Inline::code(match line {
                    Some(line) => format!("{place}:{line}"),
                    None => place,
                })]);
            }
            if let Some(info) = info {
                if !info.fixtures.is_empty() {
                    let mut item = vec![Inline::text("fixtures: ")];
                    for (index, name) in info.fixtures.iter().enumerate() {
                        if index > 0 {
                            item.push(Inline::text(", "));
                        }
                        // A fixture the runner told nothing about has no section to link to.
                        if self.fixture(name, &page.folder).is_some() {
                            item.push(Inline::link(
                                vec![Inline::text(name)],
                                Target::Anchor {
                                    anchor: format!("fixture-{}", slug(name)),
                                },
                            ));
                        } else {
                            item.push(Inline::code(name));
                        }
                    }
                    items.push(item);
                }
                for name in &info.fixtures {
                    users.entry(name.clone()).or_default().push(anchor.clone());
                    add_with_dependencies(name, &mut fixtures, &|name| {
                        self.fixture(name, &page.folder)
                    });
                }
            }
            blocks.push(Block::Definition {
                id: anchor,
                keyword: info.map_or("Step", |info| info.keyword.as_str()).to_owned(),
                expression: definition.pattern.source.clone(),
                meta: items,
                doc: info.and_then(|info| info.doc.clone()),
            });
        }
        self.fixtures_section(blocks, page, used, fixtures, &users);
    }

    /// The Fixtures section: each fixture the page's steps use, and the fixtures they depend on.
    fn fixtures_section(
        &self,
        blocks: &mut Vec<Block>,
        page: &PageInfo<'_>,
        used: &Used,
        fixtures: Vec<String>,
        users: &HashMap<String, Vec<String>>,
    ) {
        if fixtures.is_empty() {
            return;
        }
        blocks.push(heading(2, "fixtures", vec![Inline::text("Fixtures")], true));
        for name in fixtures {
            let id = format!("fixture-{}", slug(&name));
            // A fixture the runner told nothing about is left out rather than shown empty.
            let Some(fixture) = self.fixture(&name, &page.folder) else {
                continue;
            };
            let mut items = Vec::new();
            if let Some(library) = &fixture.library {
                items.push(vec![Inline::text(format!("from {library}"))]);
                if let Some(docs) = &fixture.library_docs {
                    items.push(vec![Inline::link(
                        vec![Inline::text(format!("{library} documentation"))],
                        Target::Url { url: docs.clone() },
                    )]);
                }
                blocks.push(Block::Fixture {
                    id,
                    name,
                    meta: items,
                    doc: None,
                    used_by: Vec::new(),
                });
                continue;
            }
            if let Some(path) = &fixture.path {
                items.push(vec![Inline::code(local_path(&page.folder, path.as_str()))]);
            }
            if let Some(scope) = &fixture.scope {
                items.push(vec![Inline::text(format!("scope {scope}"))]);
            }
            if fixture.uses.is_empty() {
                items.push(vec![Inline::text("uses nothing")]);
            } else {
                let mut item = vec![Inline::text("uses ")];
                for (index, dependency) in fixture.uses.iter().enumerate() {
                    if index > 0 {
                        item.push(Inline::text(", "));
                    }
                    item.push(Inline::code(dependency));
                }
                items.push(item);
            }
            let used_by = users.get(&name).map_or_default(|anchors| {
                anchors
                    .iter()
                    .filter_map(|anchor| {
                        let id = used.anchors.iter().find(|(_, value)| *value == anchor)?.0;
                        let definition = self.step_definitions.get(id.as_str())?;
                        Some(vec![Inline::link(
                            vec![Inline::code(&definition.pattern.source)],
                            Target::Anchor {
                                anchor: anchor.clone(),
                            },
                        )])
                    })
                    .collect()
            });
            blocks.push(Block::Fixture {
                id,
                name,
                meta: items,
                doc: fixture.doc.clone(),
                used_by,
            });
        }
    }

    fn api_section(&self, blocks: &mut Vec<Block>, folder: &Folder) {
        let known: BTreeSet<&Utf8Path> = self
            .project
            .files
            .iter()
            .map(|file| file.path.as_path())
            .collect();
        let mut modules = Vec::new();
        for path in &folder.code {
            match Language::from_extension(path.extension().unwrap_or("")) {
                Some(Language::Python) => {
                    // The module's name, from the packages above it, as Python finds them.
                    // A package's `__init__.py` is left out: its docstring is the page's
                    // introduction, and what it re-exports has its own module.
                    let Some(stem) = path.file_stem() else {
                        continue;
                    };
                    // A leading underscore marks a private module, as Python has it: `__init__`,
                    // `__main__` and internal modules stay out of the API.
                    if stem.starts_with('_') {
                        continue;
                    }
                    let mut parts = vec![stem];
                    let mut parent = path.parent();
                    while let Some(current) = parent {
                        if !known.contains(current.join("__init__.py").as_path()) {
                            break;
                        }
                        let Some(name) = current.file_name() else {
                            break;
                        };
                        parts.push(name);
                        parent = current.parent();
                    }
                    parts.reverse();
                    modules.push(ApiModule {
                        language: "python".into(),
                        name: parts.join("."),
                        path: path.to_string(),
                    });
                }
                Some(Language::TypeScript) if !path.as_str().ends_with(".d.ts") => {
                    modules.push(ApiModule {
                        language: "typescript".into(),
                        name: path.to_string(),
                        path: path.to_string(),
                    });
                }
                _ => {}
            }
        }
        if modules.is_empty() {
            return;
        }
        blocks.push(heading(2, "api", vec![Inline::text("API")], true));
        blocks.push(Block::Api { modules });
    }

    /// "Accepted · 2026-12-01", "Superseded by ADR-0008 · …", "Accepted · supersedes ADR-0002 · …".
    fn status_line(&self, record: &Record) -> Vec<Vec<Inline>> {
        let mut items = Vec::new();
        match record.status {
            Status::Accepted => items.push(vec![Inline::text("Accepted")]),
            Status::SupersededBy(successor) => {
                let mut item = vec![Inline::text("Superseded by ")];
                item.extend(self.record_link(successor));
                items.push(item);
            }
        }
        let replaced: Vec<&Record> = self
            .records
            .iter()
            .filter(|other| other.status == Status::SupersededBy(record.number))
            .collect();
        if !replaced.is_empty() {
            let mut item = vec![Inline::text("supersedes ")];
            for (index, other) in replaced.iter().enumerate() {
                if index > 0 {
                    item.push(Inline::text(", "));
                }
                item.extend(self.record_link(other.number));
            }
            items.push(item);
        }
        items.push(vec![Inline::text(&record.date)]);
        items
    }

    fn decisions_index(&self) -> Page {
        let blocks = self
            .records
            .iter()
            .map(|record| Block::Decision {
                id: format!("adr-{:04}", record.number),
                title: vec![Inline::link(
                    vec![Inline::text(record_heading(record))],
                    Target::page(record_id(self.project, record), None),
                )],
                meta: self.status_line(record),
                summary: record.chosen_option.clone(),
                superseded: record.is_superseded(),
            })
            .collect();
        Page {
            id: decisions_id(self.project),
            title: "Decisions".into(),
            kind: PageKind::Decisions,
            blocks,
        }
    }

    fn record_page(&self, record: &Record) -> Page {
        let mut blocks = vec![
            meta(self.status_line(record)),
            Block::Markdown {
                text: split_title(&record.body).1,
            },
        ];
        let tag = format!("@adr-{:04}", record.number);
        let section = blocks.len();
        for page in &self.pages {
            let mut items = Vec::new();
            let folder = self.folders.get(&page.folder);
            // One set of ids for the whole page, as the page itself numbers them: a scenario
            // named like one in an earlier feature gets the same suffix here as there.
            let mut ids = Ids::default();
            for reserved in ["steps", "fixtures", "api"] {
                ids.unique(reserved);
            }
            for uri in folder.map_or_default(|folder| folder.features.as_slice()) {
                let Some(document) = self.run.messages.document(uri.as_str()) else {
                    continue;
                };
                let level = Self::level_name(page, self.feature_level(uri.as_str()));
                for (scenario, anchor) in scenario_anchors(document, &mut ids) {
                    let tagged = self
                        .pickles_of(scenario)
                        .iter()
                        .any(|pickle| pickle.tags.iter().any(|candidate| candidate.name == tag));
                    if tagged {
                        let mut item = vec![Inline::link(
                            vec![Inline::text(&scenario.name)],
                            Target::page(&page.id, Some(anchor)),
                        )];
                        if !level.is_empty() {
                            item.push(Inline::text(format!(" · {level}")));
                        }
                        items.push(item);
                    }
                }
            }
            if !items.is_empty() {
                blocks.push(heading(
                    3,
                    slug(&format!("tagged-{}", page.title)),
                    vec![Inline::link(
                        vec![Inline::text(&page.title)],
                        Target::page(&page.id, None),
                    )],
                    false,
                ));
                blocks.push(Block::Links { items });
            }
        }
        // The section is shown only when a scenario carries the tag: a superseded record has none.
        if blocks.len() > section {
            blocks.insert(
                section,
                heading(
                    2,
                    "tagged",
                    vec![Inline::text(format!("Scenarios tagged {tag}"))],
                    true,
                ),
            );
        }
        Page {
            id: record_id(self.project, record),
            title: record_heading(record),
            kind: PageKind::Decision,
            blocks,
        }
    }

    fn nav(&self, site: &Site) -> Vec<NavItem> {
        let mut nav = vec![NavItem::page("Home", "index")];
        // Custom documents keep the order of `docs.include`: a folder's documents in name
        // order, a file where it is listed. Each lands in the section named after its folder.
        let mut sections: Vec<(String, Vec<NavItem>)> = Vec::new();
        for entry in &self.project.configuration.docs.include {
            let mut documents: Vec<&Page> = site
                .pages
                .iter()
                .filter(|page| {
                    page.kind == PageKind::Document
                        && (page.id == without_extension(entry)
                            || page.id.starts_with(&format!("{entry}/")))
                })
                .collect();
            documents.sort_by(|a, b| a.id.cmp(&b.id));
            for page in documents {
                let folder = Utf8Path::new(&page.id)
                    .parent()
                    .unwrap_or(Utf8Path::new(""));
                let name = folder.file_name().unwrap_or("Documents");
                let mut letters = name.chars();
                let label: String = letters
                    .next()
                    .map_or_default(|first| first.to_uppercase().chain(letters).collect());
                let item = NavItem::page(&page.title, &page.id);
                if sections
                    .iter()
                    .any(|(_, items)| items.iter().any(|existing| existing.page == item.page))
                {
                    continue;
                }
                match sections.iter_mut().find(|(existing, _)| *existing == label) {
                    Some((_, items)) => items.push(item),
                    None => sections.push((label, vec![item])),
                }
            }
        }
        for (label, children) in sections {
            nav.push(NavItem::section(label, children));
        }
        if !self.pages.is_empty() {
            let mut reference: Vec<NavItem> = self
                .pages
                .iter()
                .filter(|page| matches!(page.kind, Kind::EntryPoint(_)))
                .map(|page| NavItem::page(&page.title, &page.id))
                .collect();
            // A folder of scenarios with no code of its own, such as shared features, is not
            // code: it sits in Reference itself, before the Code reference.
            let has_code = |page: &&PageInfo<'_>| {
                self.folders
                    .get(&page.folder)
                    .is_some_and(|folder| !folder.code.is_empty())
            };
            let folders: Vec<&PageInfo<'_>> = self
                .pages
                .iter()
                .filter(|page| page.kind == Kind::Folder)
                .collect();
            for page in folders.iter().filter(|page| !has_code(page)) {
                reference.push(NavItem::page(&page.title, &page.id));
            }
            let code: Vec<&PageInfo<'_>> =
                folders.into_iter().filter(|page| has_code(page)).collect();
            if !code.is_empty() {
                reference.push(NavItem::section("Code reference", nest(&code, None)));
            }
            nav.push(NavItem::section("Reference", reference));
        }
        if !self.records.is_empty() {
            let mut children = vec![NavItem::page("Decisions", decisions_id(self.project))];
            for record in self.records {
                let mut item =
                    NavItem::page(record_heading(record), record_id(self.project, record));
                item.muted = record.is_superseded();
                children.push(item);
            }
            nav.push(NavItem::section("Decisions", children));
        }
        nav
    }
}

/// Folder pages nested as the folders are: each page under the nearest folder above it that
/// has a page.
fn nest(pages: &[&PageInfo<'_>], parent: Option<&Utf8Path>) -> Vec<NavItem> {
    pages
        .iter()
        .filter(|page| {
            let above = pages
                .iter()
                .filter(|other| {
                    other.folder != page.folder && page.folder.starts_with(&other.folder)
                })
                .max_by_key(|other| other.folder.as_str().len())
                .map(|other| other.folder.as_path());
            above == parent
        })
        .map(|page| {
            let mut item = NavItem::page(&page.title, &page.id);
            item.children = nest(pages, Some(&page.folder));
            item
        })
        .collect()
}

/// Removes the indentation Gherkin descriptions share.
fn dedent(text: &str) -> String {
    let indent = text
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                line.trim()
            } else {
                line.get(indent..).unwrap_or("").trim_end()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Each scenario of a document with the id its heading gets on the page, in page order.
fn scenario_anchors<'d>(
    document: &'d GherkinDocument,
    ids: &mut Ids,
) -> Vec<(&'d Scenario, String)> {
    let mut anchors = Vec::new();
    let Some(feature) = &document.feature else {
        return anchors;
    };
    let uri = document.uri.clone().unwrap_or_default();
    ids.unique(&slug(Utf8Path::new(&uri).file_stem().unwrap_or("feature")));
    for child in &feature.children {
        if let Some(scenario) = &child.scenario {
            anchors.push((scenario, ids.unique(&slug(&scenario.name))));
        }
        if let Some(rule) = &child.rule {
            ids.unique(&format!("rule-{}", slug(&rule.name)));
            for scenario in rule
                .children
                .iter()
                .filter_map(|child| child.scenario.as_ref())
            {
                anchors.push((scenario, ids.unique(&slug(&scenario.name))));
            }
        }
    }
    anchors
}

fn add_with_dependencies<'f>(
    name: &str,
    list: &mut Vec<String>,
    find: &dyn Fn(&str) -> Option<&'f FixtureInfo>,
) {
    if list.iter().any(|existing| existing == name) {
        return;
    }
    list.push(name.to_owned());
    if let Some(fixture) = find(name).filter(|fixture| fixture.library.is_none()) {
        for dependency in &fixture.uses {
            add_with_dependencies(dependency, list, find);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_and_placeholders() {
        assert_eq!(
            with_values("a cart with 2 items", &[(12, "2".into())]),
            vec![
                Inline::text("a cart with "),
                Inline::Value { text: "2".into() },
                Inline::text(" items"),
            ]
        );
        assert_eq!(
            with_placeholders("the file <file> holds <count>"),
            vec![
                Inline::text("the file "),
                Inline::Placeholder {
                    name: "file".into()
                },
                Inline::text(" holds "),
                Inline::Placeholder {
                    name: "count".into()
                },
            ]
        );
    }

    #[test]
    fn descriptions_lose_their_shared_indent() {
        assert_eq!(
            dedent("First line\n    second\n      third"),
            "First line\nsecond\n  third"
        );
    }
}
