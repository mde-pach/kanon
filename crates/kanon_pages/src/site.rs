//! Builds the documentation model from the project's files and a passing run (ADR-0014): Home,
//! custom documents, What it does (the entry points), How it's built (the areas), a page per
//! Feature, the Code reference (API, step definitions, fixtures), Decisions, and About.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{EntryPoint, Folder, Language, Level, Project};
use kanon_decisions::{Record, Status};
use kanon_gherkin::{
    Feature, GherkinDocument, Pickle, PickleStep, PickleStepArgument, Scenario, Step,
    StepDefinition, TestStep,
};
use kanon_imports::ImportGraph;
use regex::Regex;

use crate::ids::{Ids, slug};
use crate::links;
use crate::model::{
    ApiModule, Block, Entry, FORMAT, FixtureLine, Generated, Inline, NavItem, Page, PageKind, Site,
    StepArgument, StepLine, Target,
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

/// Kanon's own site, linked from every About page.
const KANON_SITE: &str = "https://mde-pach.github.io/kanon/";

const WHAT_IT_DOES: &str = "what-it-does";
const HOW_ITS_BUILT: &str = "how-its-built";
const REFERENCE: &str = "reference";

/// An entry point, or an area: a folder with code or scenarios, or one that holds areas.
struct Area<'a> {
    folder: Utf8PathBuf,
    id: String,
    title: String,
    /// The README after its title, or the folder's doc comment.
    intro: String,
    readme: Option<Utf8PathBuf>,
    summary: Option<String>,
    entry: Option<&'a EntryPoint>,
    /// The area above it, if any.
    parent: Option<Utf8PathBuf>,
    /// Its feature files that ran.
    features: Vec<String>,
}

/// A feature file that ran, and where its page is.
struct FeatureInfo<'a> {
    uri: String,
    id: String,
    title: String,
    folder: Utf8PathBuf,
    document: &'a GherkinDocument,
    level: Option<Level>,
    /// Each scenario's anchor on the page, by scenario id.
    anchors: HashMap<String, String>,
}

struct Context<'a> {
    project: &'a Project,
    run: &'a Run,
    records: &'a [Record],
    folders: BTreeMap<Utf8PathBuf, Folder>,
    edges: BTreeMap<Utf8PathBuf, BTreeSet<Utf8PathBuf>>,
    areas: Vec<Area<'a>>,
    /// The single area holding all others, whose README opens "How it's built" instead.
    flattened: Option<Area<'a>>,
    features: Vec<FeatureInfo<'a>>,
    test_steps: HashMap<&'a str, &'a TestStep>,
    step_definitions: HashMap<&'a str, &'a StepDefinition>,
    step_infos: HashMap<&'a str, &'a StepInfo>,
    /// Each folder holding step definitions, and its Steps page.
    step_pages: BTreeMap<Utf8PathBuf, String>,
    /// Each step definition's page and anchor.
    step_places: HashMap<&'a str, (String, String)>,
    /// Each fixture the project defines, and its page.
    fixture_pages: Vec<(&'a FixtureInfo, String)>,
    by_tag: bool,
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
    let mut context = Context {
        project,
        run,
        records,
        edges: graph.folder_edges(project),
        areas: Vec::new(),
        flattened: None,
        features: Vec::new(),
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
        step_pages: BTreeMap::new(),
        step_places: HashMap::new(),
        fixture_pages: Vec::new(),
        by_tag: false,
        folders,
    };
    context.find_areas();
    context.find_features();
    context.find_steps();
    context.find_fixtures();
    context.by_tag = context
        .run
        .messages
        .pickles
        .iter()
        .any(|pickle| !pickle.tags.is_empty());

    let mut site = Site {
        format: FORMAT,
        generated: Generated {
            date: today(),
            commit: commit(&project.root),
        },
        pages: Vec::new(),
        nav: Vec::new(),
    };
    site.pages = context.pages()?;
    site.pages.push(about_page(&site.generated));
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

/// The first sentence of the first paragraph of some Markdown, with links reduced to their
/// text: what a listing shows of a README, a Feature's description or a doc comment.
fn first_sentence(markdown: &str) -> Option<String> {
    let mut paragraph = String::new();
    let mut in_code = false;
    for line in markdown.lines() {
        let line = line.trim();
        if line.starts_with("```") {
            in_code = !in_code;
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        let not_prose = ["#", "<", "|", ">", "- ", "* ", "!["]
            .iter()
            .any(|prefix| line.starts_with(prefix));
        if in_code || line.is_empty() || not_prose {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(line);
    }
    let links = Regex::new(r"\[([^\]]*)\]\([^)]*\)").expect("valid pattern");
    let plain = links.replace_all(&paragraph, "$1").into_owned();
    if plain.is_empty() {
        return None;
    }
    let chars: Vec<(usize, char)> = plain.char_indices().collect();
    for (index, (offset, char)) in chars.iter().enumerate() {
        let ends = matches!(char, '.' | '!' | '?')
            && chars
                .get(index + 1)
                .is_none_or(|(_, next)| next.is_whitespace());
        if ends {
            return Some(plain[..offset + char.len_utf8()].to_owned());
        }
    }
    Some(plain)
}

fn without_extension(path: &str) -> String {
    Utf8Path::new(path).with_extension("").into_string()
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

fn section(id: &str, title: &str) -> Block {
    heading(2, id, vec![Inline::text(title)], true)
}

fn markdown(text: impl Into<String>) -> Block {
    Block::Markdown { text: text.into() }
}

fn link(text: impl Into<String>, target: Target) -> Vec<Inline> {
    vec![Inline::link(vec![Inline::text(text)], target)]
}

fn joined(label: &str, links: Vec<Vec<Inline>>) -> Vec<Inline> {
    let mut item = vec![Inline::text(format!("{label} "))];
    for (index, link) in links.into_iter().enumerate() {
        if index > 0 {
            item.push(Inline::text(", "));
        }
        item.extend(link);
    }
    item
}

/// A folder's path as shown, or nothing for the project's root.
fn shown_path(folder: &Utf8Path) -> Option<String> {
    (!folder.as_str().is_empty() && folder != ".").then(|| format!("{folder}/"))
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

/// A path shown relative to a folder, when it is inside it.
fn local_path(folder: &Utf8Path, path: &str) -> String {
    Utf8Path::new(path)
        .strip_prefix(folder)
        .map_or_else(|_| path.to_owned(), ToString::to_string)
}

/// How long a fixture lives, in words, from the runner's scope.
fn lifetime(scope: &str) -> &str {
    match scope {
        "function" | "test" => "per scenario",
        "class" => "per class",
        "module" | "file" => "per file",
        "package" => "per package",
        "session" => "per run",
        "worker" => "per worker",
        other => other,
    }
}

/// Each scenario of a document with its anchor on the Feature's page, in page order.
fn scenario_anchors(document: &GherkinDocument) -> HashMap<String, String> {
    let mut ids = Ids::default();
    for reserved in ["rules", "how-it-s-tested", "scenarios"] {
        ids.unique(reserved);
    }
    let mut anchors = HashMap::new();
    let Some(feature) = &document.feature else {
        return anchors;
    };
    for child in &feature.children {
        if let Some(scenario) = &child.scenario {
            anchors.insert(scenario.id.clone(), ids.unique(&slug(&scenario.name)));
        }
        if let Some(rule) = &child.rule {
            anchors.insert(
                rule.id.clone(),
                ids.unique(&format!("rule-{}", slug(&rule.name))),
            );
            for scenario in rule
                .children
                .iter()
                .filter_map(|child| child.scenario.as_ref())
            {
                anchors.insert(scenario.id.clone(), ids.unique(&slug(&scenario.name)));
            }
        }
    }
    anchors
}

impl<'a> Context<'a> {
    /// Every page, in the order the model lists them.
    fn pages(&self) -> Result<Vec<Page>, PagesError> {
        let mut pages = Vec::new();
        pages.push(self.home()?);
        for document in custom_documents(self.project) {
            pages.push(self.document(&document)?);
        }
        if self.areas.iter().any(|area| area.entry.is_some()) {
            pages.push(self.what_it_does());
        }
        if self.areas.iter().any(|area| area.entry.is_none()) {
            pages.push(self.how_its_built());
        }
        for area in &self.areas {
            pages.push(self.area_page(area));
        }
        for feature in &self.features {
            pages.push(self.feature_page(feature));
        }
        if self.by_tag {
            pages.push(self.by_tag_page());
        }
        pages.push(self.reference_index());
        for path in self.code_folders() {
            pages.push(self.code_page(&path));
        }
        for (folder, id) in &self.step_pages {
            pages.push(self.steps_page(folder, id));
        }
        for (fixture, id) in &self.fixture_pages {
            pages.push(self.fixture_page(fixture, id));
        }
        if !self.records.is_empty() {
            pages.push(self.decisions_index());
            for record in self.records {
                pages.push(self.record_page(record));
            }
        }
        Ok(pages)
    }

    fn folder_intro(&self, folder: &Utf8Path) -> (String, Option<String>, Option<Utf8PathBuf>) {
        let readme = self
            .folders
            .get(folder)
            .and_then(|folder| folder.readme.clone());
        let text = readme
            .as_ref()
            .and_then(|path| fs::read_to_string(self.project.root.join(path)).ok());
        match text {
            Some(text) => {
                let (title, body) = split_title(&text);
                (body, title, readme)
            }
            None => (
                kanon_imports::folder_doc_comment(self.project, folder).unwrap_or_default(),
                None,
                None,
            ),
        }
    }

    /// The entry points, then every folder with code or scenarios and every folder with a
    /// README above them, nested as the folders are.
    fn find_areas(&mut self) {
        let root = |path: &Utf8Path| path.as_str().is_empty() || path == ".";
        for entry in &self.project.configuration.entry_points {
            let (intro, _, readme) = self.folder_intro(&entry.path);
            self.areas.push(Area {
                id: format!("{WHAT_IT_DOES}/{}/index", entry.path),
                title: entry.name.clone(),
                summary: first_sentence(&intro),
                intro,
                readme,
                entry: Some(entry),
                parent: None,
                features: self.folders.get(&entry.path).map_or_default(|folder| {
                    folder.features.iter().map(ToString::to_string).collect()
                }),
                folder: entry.path.clone(),
            });
        }
        let mut chosen: BTreeSet<Utf8PathBuf> = self
            .folders
            .iter()
            .filter(|(path, folder)| {
                !root(path)
                    && self.project.entry_point(path).is_none()
                    && (!folder.code.is_empty() || !folder.features.is_empty())
            })
            .map(|(path, _)| path.clone())
            .collect();
        // A folder with a README above an area describes the areas it holds.
        let above: Vec<Utf8PathBuf> = chosen
            .iter()
            .flat_map(|path| path.ancestors().skip(1))
            .filter(|path| !root(path) && self.project.entry_point(path).is_none())
            // A folder with its own kanon.toml is another project, such as a submodule.
            .filter(|path| !self.project.root.join(path).join("kanon.toml").is_file())
            .filter(|path| {
                self.folders
                    .get(*path)
                    .is_some_and(|folder| folder.readme.is_some())
            })
            .map(Utf8Path::to_owned)
            .collect();
        chosen.extend(above);
        for path in &chosen {
            let (intro, title, readme) = self.folder_intro(path);
            let parent = path
                .ancestors()
                .skip(1)
                .find(|candidate| chosen.contains(*candidate))
                .map(Utf8Path::to_owned);
            self.areas.push(Area {
                id: format!("{HOW_ITS_BUILT}/{path}/index"),
                title: title
                    .unwrap_or_else(|| path.file_name().unwrap_or(path.as_str()).to_owned()),
                summary: first_sentence(&intro),
                intro,
                readme,
                entry: None,
                parent,
                features: self.folders.get(path).map_or_default(|folder| {
                    folder.features.iter().map(ToString::to_string).collect()
                }),
                folder: path.clone(),
            });
        }
        // A single area holding all the others, with nothing of its own, opens "How it's
        // built" with its README rather than being a page of its own.
        let tops: Vec<usize> = self
            .areas
            .iter()
            .enumerate()
            .filter(|(_, area)| area.entry.is_none() && area.parent.is_none())
            .map(|(index, _)| index)
            .collect();
        if let [only] = tops[..] {
            let area = &self.areas[only];
            let own = self
                .folders
                .get(&area.folder)
                .is_some_and(|folder| !folder.code.is_empty() || !folder.features.is_empty());
            let has_children = self
                .areas
                .iter()
                .any(|other| other.parent.as_ref() == Some(&area.folder));
            if !own && has_children {
                let flattened = self.areas.remove(only);
                for other in &mut self.areas {
                    if other.parent.as_ref() == Some(&flattened.folder) {
                        other.parent = None;
                    }
                }
                self.flattened = Some(flattened);
            }
        }
    }

    fn find_features(&mut self) {
        let mut features = Vec::new();
        for area in &self.areas {
            let prefix = if area.entry.is_some() {
                WHAT_IT_DOES
            } else {
                HOW_ITS_BUILT
            };
            for uri in &area.features {
                let Some(document) = self.run.messages.document(uri) else {
                    continue;
                };
                let Some(feature) = &document.feature else {
                    continue;
                };
                features.push(FeatureInfo {
                    uri: uri.clone(),
                    id: format!("{prefix}/{}", without_extension(uri)),
                    title: feature.name.clone(),
                    folder: area.folder.clone(),
                    level: self.feature_level(uri),
                    anchors: scenario_anchors(document),
                    document,
                });
            }
        }
        self.features = features;
    }

    /// The folder a step definition belongs to: the one its tests folder sits in, or its own.
    fn definition_folder(&self, uri: &str) -> Utf8PathBuf {
        self.project
            .files
            .iter()
            .find(|file| file.path == uri)
            .map_or_else(
                || {
                    Utf8Path::new(uri)
                        .parent()
                        .unwrap_or(Utf8Path::new(""))
                        .to_owned()
                },
                |file| file.folder().to_owned(),
            )
    }

    fn find_steps(&mut self) {
        let mut definitions: Vec<&'a StepDefinition> =
            self.step_definitions.values().copied().collect();
        definitions.sort_by_key(|definition| {
            (
                definition.source_reference.uri.clone().unwrap_or_default(),
                definition
                    .source_reference
                    .location
                    .map_or(0, |location| location.line),
            )
        });
        let mut ids: BTreeMap<Utf8PathBuf, Ids> = BTreeMap::new();
        for definition in definitions {
            let uri = definition.source_reference.uri.clone().unwrap_or_default();
            let folder = self.definition_folder(&uri);
            let page = self.step_pages.entry(folder.clone()).or_insert_with(|| {
                match shown_path(&folder) {
                    Some(path) => format!("{REFERENCE}/{path}steps"),
                    None => format!("{REFERENCE}/steps"),
                }
            });
            let anchor = ids
                .entry(folder)
                .or_default()
                .unique(&format!("step-{}", slug(&definition.pattern.source)));
            self.step_places
                .insert(definition.id.as_str(), (page.clone(), anchor));
        }
    }

    fn find_fixtures(&mut self) {
        let mut ids = Ids::default();
        for fixture in &self.run.fixtures {
            if fixture.library.is_some() {
                continue;
            }
            let id = ids.unique(&slug(&fixture.name));
            self.fixture_pages
                .push((fixture, format!("{REFERENCE}/fixtures/{id}")));
        }
    }

    /// The code of the definition at `line` of `path`, read from the project.
    fn implementation(&self, path: &str, line: u32) -> Option<Block> {
        kanon_imports::definition_source(&self.project.root, path, line).map(|source| {
            Block::Implementation {
                language: source.language.into(),
                code: source.code,
            }
        })
    }

    fn feature_level(&self, uri: &str) -> Option<Level> {
        self.project
            .files
            .iter()
            .find(|file| file.path == uri)
            .and_then(|file| file.test.as_ref())
            .and_then(|test| test.level)
    }

    /// "By tag" sits in What it does, or in How it's built when there is no entry point.
    fn by_tag_id(&self) -> String {
        let section = if self.areas.iter().any(|area| area.entry.is_some()) {
            WHAT_IT_DOES
        } else {
            HOW_ITS_BUILT
        };
        format!("{section}/by-tag")
    }

    fn area_of(&self, folder: &Utf8Path) -> Option<&Area<'a>> {
        self.areas.iter().find(|area| area.folder == folder)
    }

    /// A link to a folder's page in What it does or How it's built, or its path.
    fn area_link(&self, folder: &Utf8Path) -> Vec<Inline> {
        match self.area_of(folder) {
            Some(area) => link(&area.title, Target::page(&area.id, None)),
            None => vec![Inline::code(format!("{folder}/"))],
        }
    }

    fn code_id(folder: &Utf8Path) -> String {
        format!("{REFERENCE}/{folder}/index")
    }

    /// Folders with code of their own, which get a Code reference page.
    fn code_folders(&self) -> Vec<Utf8PathBuf> {
        self.folders
            .iter()
            .filter(|(path, folder)| shown_path(path).is_some() && !folder.code.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }

    fn code_link(&self, folder: &Utf8Path) -> Vec<Inline> {
        let has_page = self
            .folders
            .get(folder)
            .is_some_and(|candidate| !candidate.code.is_empty());
        if has_page && shown_path(folder).is_some() {
            let title = self
                .area_of(folder)
                .map_or_else(|| folder.to_string(), |area| area.title.clone());
            link(title, Target::page(Self::code_id(folder), None))
        } else {
            vec![Inline::code(format!("{folder}/"))]
        }
    }

    fn record_link(&self, number: u32) -> Vec<Inline> {
        match self.records.iter().find(|record| record.number == number) {
            Some(record) => link(
                record.label(),
                Target::page(record_id(self.project, record), None),
            ),
            None => vec![Inline::text(format!("ADR-{number:04}"))],
        }
    }

    fn reach_line(
        &self,
        folder: &Utf8Path,
        to_link: &dyn Fn(&Utf8Path) -> Vec<Inline>,
    ) -> Vec<Vec<Inline>> {
        let mut items = Vec::new();
        if let Some(path) = shown_path(folder) {
            items.push(vec![Inline::code(path)]);
        }
        let reaches: Vec<Vec<Inline>> = self
            .edges
            .get(folder)
            .into_iter()
            .flatten()
            .map(|target| to_link(target))
            .collect();
        if !reaches.is_empty() {
            items.push(joined("reaches", reaches));
        }
        let reached_from: Vec<Vec<Inline>> = self
            .edges
            .iter()
            .filter(|(_, targets)| targets.contains(folder))
            .map(|(source, _)| to_link(source))
            .collect();
        if !reached_from.is_empty() {
            items.push(joined("reached from", reached_from));
        }
        items
    }

    fn interface_docs(entry: &EntryPoint) -> Option<Vec<Inline>> {
        let docs = entry.interface_docs.as_ref()?;
        let is_link =
            docs.starts_with("http://") || docs.starts_with("https://") || docs.starts_with('/');
        let shown = if is_link {
            Inline::link(vec![Inline::text(docs)], Target::Url { url: docs.clone() })
        } else {
            Inline::code(docs)
        };
        Some(vec![Inline::text("interface "), shown])
    }

    fn features_of(&self, folder: &Utf8Path) -> Vec<&FeatureInfo<'a>> {
        self.features
            .iter()
            .filter(|feature| feature.folder == folder)
            .collect()
    }

    fn children_of(&self, folder: Option<&Utf8Path>) -> Vec<&Area<'a>> {
        self.areas
            .iter()
            .filter(|area| area.entry.is_none() && area.parent.as_deref() == folder)
            .collect()
    }

    fn feature_entries(features: &[&FeatureInfo<'a>]) -> Block {
        Block::Entries {
            items: features
                .iter()
                .map(|feature| Entry {
                    title: link(&feature.title, Target::page(&feature.id, None)),
                    summary: feature
                        .document
                        .feature
                        .as_ref()
                        .and_then(|it| first_sentence(&dedent(it.description.trim()))),
                })
                .collect(),
        }
    }

    fn area_entries(areas: &[&Area<'a>]) -> Block {
        Block::Entries {
            items: areas
                .iter()
                .map(|area| Entry {
                    title: link(&area.title, Target::page(&area.id, None)),
                    summary: area.summary.clone(),
                })
                .collect(),
        }
    }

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
        let mut blocks = vec![markdown(&text)];
        let cards = |areas: Vec<&Area<'a>>| Block::Cards {
            items: areas
                .iter()
                .map(|area| Entry {
                    title: link(&area.title, Target::page(&area.id, None)),
                    summary: area.summary.clone(),
                })
                .collect(),
        };
        let entries: Vec<&Area<'a>> = self
            .areas
            .iter()
            .filter(|area| area.entry.is_some())
            .collect();
        if !entries.is_empty() {
            blocks.push(section("what-it-does", "What it does"));
            blocks.push(cards(entries));
        }
        let tops = self.children_of(None);
        if !tops.is_empty() {
            blocks.push(section("how-it-s-built", "How it's built"));
            blocks.push(cards(tops));
        }
        Ok(Page {
            id: "index".into(),
            title: split_title(&text).0.unwrap_or_else(|| "Home".into()),
            kind: PageKind::Home,
            source: self
                .project
                .root
                .join(path)
                .is_file()
                .then(|| path.to_string()),
            blocks,
        })
    }

    fn document(&self, path: &Utf8Path) -> Result<Page, PagesError> {
        let text = read(self.project, path)?;
        Ok(Page {
            id: without_extension(path.as_str()),
            title: split_title(&text)
                .0
                .unwrap_or_else(|| path.file_stem().unwrap_or(path.as_str()).to_owned()),
            kind: PageKind::Document,
            source: Some(path.to_string()),
            blocks: vec![markdown(text)],
        })
    }

    fn what_it_does(&self) -> Page {
        let mut blocks = vec![Block::Paragraph {
            text: vec![Inline::text(
                "What the system offers the people and programs that use it, entry point by entry point.",
            )],
        }];
        for area in self.areas.iter().filter(|area| area.entry.is_some()) {
            blocks.push(heading(
                2,
                slug(&area.title),
                link(&area.title, Target::page(&area.id, None)),
                true,
            ));
            if let Some(docs) = area.entry.and_then(Self::interface_docs) {
                blocks.push(meta(vec![docs]));
            }
            if let Some(summary) = &area.summary {
                blocks.push(markdown(summary));
            }
            blocks.push(Self::feature_entries(&self.features_of(&area.folder)));
        }
        if self.by_tag {
            blocks.push(section("other-views", "Other views"));
            blocks.push(Block::Entries {
                items: vec![Entry {
                    title: link("By tag", Target::page(self.by_tag_id(), None)),
                    summary: Some("The same scenarios, grouped by their tags.".into()),
                }],
            });
        }
        Page {
            id: format!("{WHAT_IT_DOES}/index"),
            title: "What it does".into(),
            kind: PageKind::WhatItDoes,
            source: None,
            blocks,
        }
    }

    fn how_its_built(&self) -> Page {
        let mut blocks = Vec::new();
        if let Some(flattened) = self
            .flattened
            .as_ref()
            .filter(|area| !area.intro.is_empty())
        {
            blocks.push(markdown(&flattened.intro));
        }
        for area in self.children_of(None) {
            blocks.push(heading(
                2,
                slug(&area.title),
                link(&area.title, Target::page(&area.id, None)),
                true,
            ));
            let mut items = Vec::new();
            if let Some(path) = shown_path(&area.folder) {
                items.push(vec![Inline::code(path)]);
            }
            let uses: Vec<Vec<Inline>> = self
                .edges
                .get(&area.folder)
                .into_iter()
                .flatten()
                .map(|target| self.area_link(target))
                .collect();
            if !uses.is_empty() {
                items.push(joined("uses", uses));
            }
            blocks.push(meta(items));
            if let Some(summary) = &area.summary {
                blocks.push(markdown(summary));
            }
            let features = self.features_of(&area.folder);
            if !features.is_empty() {
                blocks.push(Self::feature_entries(&features));
            }
            let children = self.children_of(Some(&area.folder));
            if !children.is_empty() {
                blocks.push(Block::Label {
                    text: "Sub-areas".into(),
                });
                blocks.push(Self::area_entries(&children));
            }
        }
        Page {
            id: format!("{HOW_ITS_BUILT}/index"),
            title: "How it's built".into(),
            kind: PageKind::HowItsBuilt,
            source: self
                .flattened
                .as_ref()
                .and_then(|area| area.readme.as_ref().map(ToString::to_string)),
            blocks,
        }
    }

    fn area_page(&self, area: &Area<'a>) -> Page {
        let mut items = self.reach_line(&area.folder, &|folder| self.area_link(folder));
        if let Some(docs) = area.entry.and_then(Self::interface_docs) {
            items.push(docs);
        }
        let mut blocks = Vec::new();
        if !items.is_empty() {
            blocks.push(meta(items));
        }
        if !area.intro.is_empty() {
            blocks.push(markdown(&area.intro));
        }
        let children: Vec<&Area<'a>> = if area.entry.is_some() {
            Vec::new()
        } else {
            self.children_of(Some(&area.folder))
        };
        if !children.is_empty() {
            blocks.push(section("sub-areas", "Sub-areas"));
            blocks.push(Self::area_entries(&children));
        }
        let features = self.features_of(&area.folder);
        if !features.is_empty() {
            blocks.push(section("features", "Features"));
            blocks.push(Self::feature_entries(&features));
            self.how_tested(&mut blocks, area, &features);
            let mut numbers: Vec<u32> = features
                .iter()
                .flat_map(|feature| self.tagged_records(feature))
                .collect();
            numbers.sort_unstable();
            numbers.dedup();
            let records: Vec<&Record> = numbers
                .iter()
                .filter_map(|number| self.records.iter().find(|record| record.number == *number))
                .collect();
            if !records.is_empty() {
                blocks.push(section("decisions", "Decisions"));
                blocks.push(Block::Entries {
                    items: records
                        .iter()
                        .map(|record| Entry {
                            title: link(
                                record_heading(record),
                                Target::page(record_id(self.project, record), None),
                            ),
                            summary: record.chosen_option.clone(),
                        })
                        .collect(),
                });
            }
        }
        if self.code_folders().contains(&area.folder) {
            blocks.push(Block::Paragraph {
                text: joined("Code reference:", vec![self.code_link(&area.folder)]),
            });
        }
        Page {
            id: area.id.clone(),
            title: area.title.clone(),
            kind: if area.entry.is_some() {
                PageKind::EntryPoint
            } else {
                PageKind::Area
            },
            source: area.readme.as_ref().map(ToString::to_string),
            blocks,
        }
    }

    /// The decision numbers a Feature's scenarios are tagged with.
    fn tagged_records(&self, feature: &FeatureInfo<'a>) -> Vec<u32> {
        let mut numbers: Vec<u32> = self
            .pickles_of_document(feature.document)
            .iter()
            .flat_map(|pickle| &pickle.tags)
            .filter_map(|tag| tag.name.strip_prefix("@adr-")?.parse().ok())
            .collect();
        numbers.sort_unstable();
        numbers.dedup();
        numbers
    }

    fn pickles_of_document(&self, document: &GherkinDocument) -> Vec<&'a Pickle> {
        self.run
            .messages
            .pickles
            .iter()
            .filter(|pickle| Some(pickle.uri.as_str()) == document.uri.as_deref())
            .collect()
    }

    /// "How it's tested": a fixed sentence for the kind of scenario, then each fixture the
    /// steps use, with the first sentence of its doc comment and what it is built from.
    fn how_tested(&self, blocks: &mut Vec<Block>, area: &Area<'a>, features: &[&FeatureInfo<'a>]) {
        let mut sentences = Vec::new();
        if area.entry.is_some() {
            sentences.push(format!(
                "These scenarios drive {} from outside, with the whole system behind it.",
                area.title
            ));
        } else {
            let levels: BTreeSet<Option<Level>> =
                features.iter().map(|feature| feature.level).collect();
            if levels.contains(&Some(Level::Unit)) {
                sentences.push(format!(
                    "These scenarios run the {} code on its own; code from other folders is replaced.",
                    area.title
                ));
            }
            if levels.contains(&Some(Level::Integration)) {
                sentences.push(format!(
                    "These scenarios run the {} code with the code it reaches, and may connect to the project's local hosts.",
                    area.title
                ));
            }
        }
        let mut names: Vec<String> = Vec::new();
        for feature in features {
            for name in self.fixtures_of(feature) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        if sentences.is_empty() && names.is_empty() {
            return;
        }
        if !names.is_empty() {
            sentences.push(if sentences.is_empty() {
                "These scenarios start from:".into()
            } else {
                "They start from:".into()
            });
        }
        blocks.push(section("how-it-s-tested", "How it's tested"));
        blocks.push(Block::Paragraph {
            text: vec![Inline::text(sentences.join(" "))],
        });
        if !names.is_empty() {
            let mut seen = Vec::new();
            blocks.push(Block::Fixtures {
                items: names
                    .iter()
                    .map(|name| self.fixture_line(name, &area.folder, &mut seen))
                    .collect(),
            });
        }
    }

    /// The fixtures the steps of a Feature's scenarios receive, in order of first use.
    fn fixtures_of(&self, feature: &FeatureInfo<'a>) -> Vec<String> {
        let mut names = Vec::new();
        for pickle in self.pickles_of_document(feature.document) {
            for pickle_step in &pickle.steps {
                let Some(info) = self
                    .test_steps
                    .get(pickle_step.id.as_str())
                    .and_then(|step| step.step_definition_ids.as_ref())
                    .and_then(|ids| ids.first())
                    .and_then(|id| self.step_infos.get(id.as_str()))
                else {
                    continue;
                };
                for name in &info.fixtures {
                    if !names.contains(name) {
                        names.push(name.clone());
                    }
                }
            }
        }
        names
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

    fn fixture_page_of(&self, fixture: &FixtureInfo) -> Option<&str> {
        self.fixture_pages
            .iter()
            .find(|(candidate, _)| std::ptr::eq(*candidate, fixture))
            .map(|(_, id)| id.as_str())
    }

    fn fixture_line(&self, name: &str, folder: &Utf8Path, seen: &mut Vec<String>) -> FixtureLine {
        let fixture = self.fixture(name, folder);
        let mut line = FixtureLine {
            name: name.to_owned(),
            target: None,
            summary: None,
            library: None,
            children: Vec::new(),
        };
        let Some(fixture) = fixture else {
            return line;
        };
        if let Some(library) = &fixture.library {
            line.library = Some(library.clone());
            line.target = fixture.library_docs.clone().map(|url| Target::Url { url });
            return line;
        }
        line.target = self
            .fixture_page_of(fixture)
            .map(|id| Target::page(id, None));
        line.summary = fixture.doc.as_deref().and_then(first_sentence);
        // A fixture already shown higher in the list is not expanded again.
        if !seen.iter().any(|existing| existing == name) {
            seen.push(name.to_owned());
            line.children = fixture
                .uses
                .iter()
                .map(|dependency| self.fixture_line(dependency, folder, seen))
                .collect();
        }
        line
    }

    fn feature_page(&self, info: &FeatureInfo<'a>) -> Page {
        let feature = info
            .document
            .feature
            .as_ref()
            .expect("features have a Feature");
        let area = self
            .area_of(&info.folder)
            .expect("features belong to an area");
        let mut items = vec![vec![Inline::code(&info.uri)]];
        for number in feature
            .tags
            .iter()
            .filter_map(|tag| tag.name.strip_prefix("@adr-")?.parse::<u32>().ok())
        {
            items.push(self.record_link(number));
        }
        let mut blocks = vec![meta(items), section("rules", "Rules")];
        let description = feature.description.trim();
        if !description.is_empty() {
            blocks.push(markdown(dedent(description)));
        }
        let mut scenarios = Vec::new();
        for child in &feature.children {
            if let Some(scenario) = &child.scenario {
                scenarios.push(scenario);
            }
            if let Some(rule) = &child.rule {
                scenarios.extend(
                    rule.children
                        .iter()
                        .filter_map(|child| child.scenario.as_ref()),
                );
            }
        }
        blocks.push(Block::Links {
            items: scenarios
                .iter()
                .map(|scenario| {
                    link(
                        &scenario.name,
                        Target::Anchor {
                            anchor: info.anchors[&scenario.id].clone(),
                        },
                    )
                })
                .collect(),
        });
        self.how_tested(&mut blocks, area, &[info]);
        blocks.push(section("scenarios", "Scenarios"));
        self.feature_children(&mut blocks, feature, info);
        let why: Vec<Vec<Inline>> = self
            .tagged_records(info)
            .into_iter()
            .filter(|number| self.records.iter().any(|record| record.number == *number))
            .map(|number| self.record_link(number))
            .collect();
        if !why.is_empty() {
            blocks.push(Block::Paragraph {
                text: joined("Why:", why),
            });
        }
        Page {
            id: info.id.clone(),
            title: info.title.clone(),
            kind: PageKind::Feature,
            source: Some(info.uri.clone()),
            blocks,
        }
    }

    fn feature_children(&self, blocks: &mut Vec<Block>, feature: &Feature, info: &FeatureInfo<'a>) {
        for child in &feature.children {
            if let Some(background) = &child.background {
                self.background(blocks, &background.keyword, &background.steps);
            }
            if let Some(scenario) = &child.scenario {
                self.scenario(blocks, scenario, 3, info);
            }
            if let Some(rule) = &child.rule {
                blocks.push(heading(
                    3,
                    info.anchors[&rule.id].clone(),
                    vec![Inline::text(format!("{}: {}", rule.keyword, rule.name))],
                    false,
                ));
                let description = rule.description.trim();
                if !description.is_empty() {
                    blocks.push(markdown(dedent(description)));
                }
                for rule_child in &rule.children {
                    if let Some(background) = &rule_child.background {
                        self.background(blocks, &background.keyword, &background.steps);
                    }
                    if let Some(scenario) = &rule_child.scenario {
                        self.scenario(blocks, scenario, 4, info);
                    }
                }
            }
        }
    }

    fn background(&self, blocks: &mut Vec<Block>, keyword: &str, steps: &[Step]) {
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
                self.step_line(step, pickle_step, false)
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
        info: &FeatureInfo<'a>,
    ) {
        blocks.push(heading(
            level,
            info.anchors[&scenario.id].clone(),
            vec![Inline::text(&scenario.name)],
            false,
        ));
        let description = scenario.description.trim();
        if !description.is_empty() {
            blocks.push(markdown(dedent(description)));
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
                        Some(self.step_line(own_step(pickle_step)?, Some(pickle_step), false))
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
                self.step_line(step, pickle_step, true)
            })
            .collect();
        blocks.push(Block::Steps { steps: lines });
        for examples in &scenario.examples {
            let title = if examples.name.is_empty() {
                examples.keyword.clone()
            } else {
                format!("{}: {}", examples.keyword, examples.name)
            };
            let cells = |row: &kanon_gherkin::TableRow| -> Vec<String> {
                row.cells.iter().map(|cell| cell.value.clone()).collect()
            };
            blocks.push(Block::Examples {
                title,
                header: examples.table_header.as_ref().map_or_default(cells),
                rows: examples.table_body.iter().map(cells).collect(),
            });
        }
    }

    /// One step: its keyword, its text with the matched values, and its step definition.
    fn step_line(&self, step: &Step, pickle_step: Option<&PickleStep>, outline: bool) -> StepLine {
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
            .and_then(|id| self.step_places.get(id.as_str()))
            .map(|(page, anchor)| Target::page(page, Some(anchor.clone())));
        StepLine {
            keyword: step.keyword.trim().to_owned(),
            text,
            definition,
            argument,
        }
    }

    fn by_tag_page(&self) -> Page {
        let mut tags: BTreeMap<String, Vec<&FeatureInfo<'a>>> = BTreeMap::new();
        for feature in &self.features {
            for pickle in self.pickles_of_document(feature.document) {
                for tag in &pickle.tags {
                    let list = tags.entry(tag.name.clone()).or_default();
                    if !list.iter().any(|existing| existing.id == feature.id) {
                        list.push(feature);
                    }
                }
            }
        }
        let mut blocks = vec![Block::Paragraph {
            text: vec![Inline::text(
                "The same scenarios, grouped by the tags the project gives them.",
            )],
        }];
        for (tag, features) in tags.iter().filter(|(tag, _)| !tag.starts_with("@adr-")) {
            blocks.push(heading(2, slug(tag), vec![Inline::code(tag)], true));
            blocks.push(Self::feature_entries(features));
        }
        let decisions: Vec<Entry> = tags
            .iter()
            .filter_map(|(tag, features)| {
                let number: u32 = tag.strip_prefix("@adr-")?.parse().ok()?;
                let mut title = vec![Inline::code(tag)];
                title.push(Inline::text(" "));
                title.extend(self.record_link(number));
                Some(Entry {
                    title,
                    summary: Some(
                        features
                            .iter()
                            .map(|feature| feature.title.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                })
            })
            .collect();
        if !decisions.is_empty() {
            blocks.push(section("decisions", "Decisions"));
            blocks.push(Block::Entries { items: decisions });
        }
        Page {
            id: self.by_tag_id(),
            title: "By tag".into(),
            kind: PageKind::ByTag,
            source: None,
            blocks,
        }
    }

    fn reference_index(&self) -> Page {
        let mut blocks = Vec::new();
        let folders = self.code_folders();
        if !folders.is_empty() {
            blocks.push(section("folders", "Folders"));
            blocks.push(Block::Entries {
                items: folders
                    .iter()
                    .map(|folder| {
                        let mut title = vec![Inline::link(
                            vec![Inline::code(format!("{folder}/"))],
                            Target::page(Self::code_id(folder), None),
                        )];
                        if let Some(area) = self.area_of(folder) {
                            title.push(Inline::text(format!(" {}", area.title)));
                        }
                        Entry {
                            title,
                            summary: self.area_of(folder).and_then(|area| area.summary.clone()),
                        }
                    })
                    .collect(),
            });
        }
        if !self.fixture_pages.is_empty() {
            blocks.push(section("fixtures", "Fixtures"));
            blocks.push(Block::Entries {
                items: self
                    .fixture_pages
                    .iter()
                    .map(|(fixture, id)| Entry {
                        title: vec![Inline::link(
                            vec![Inline::code(&fixture.name)],
                            Target::page(id, None),
                        )],
                        summary: fixture.doc.as_deref().and_then(first_sentence),
                    })
                    .collect(),
            });
        }
        Page {
            id: format!("{REFERENCE}/index"),
            title: "Code reference".into(),
            kind: PageKind::CodeReference,
            source: None,
            blocks,
        }
    }

    fn code_page(&self, folder: &Utf8Path) -> Page {
        let mut items = self.reach_line(folder, &|other| self.code_link(other));
        if let Some(area) = self.area_of(folder) {
            items.push(joined(
                "scenarios on",
                vec![link(&area.title, Target::page(&area.id, None))],
            ));
        }
        let mut blocks = vec![meta(items)];
        if let Some(summary) = self.area_of(folder).and_then(|area| area.summary.clone()) {
            blocks.push(markdown(summary));
        }
        if let Some(code) = self.folders.get(folder) {
            self.api_section(&mut blocks, code);
        }
        if let Some(steps) = self.step_pages.get(folder) {
            blocks.push(Block::Paragraph {
                text: joined(
                    "Step definitions:",
                    vec![link("Step definitions", Target::page(steps, None))],
                ),
            });
        }
        let title = self.area_of(folder).map_or_else(
            || folder.file_name().unwrap_or(folder.as_str()).to_owned(),
            |area| area.title.clone(),
        );
        Page {
            id: Self::code_id(folder),
            title,
            kind: PageKind::CodeFolder,
            source: None,
            blocks,
        }
    }

    fn steps_page(&self, folder: &Utf8Path, id: &str) -> Page {
        let mut definitions: Vec<(&&'a StepDefinition, &(String, String))> = self
            .step_definitions
            .iter()
            .filter_map(|(key, definition)| Some((definition, self.step_places.get(key)?)))
            .filter(|(_, (page, _))| page == id)
            .collect();
        definitions.sort_by_key(|(definition, _)| {
            (
                definition.source_reference.uri.clone().unwrap_or_default(),
                definition
                    .source_reference
                    .location
                    .map_or(0, |location| location.line),
            )
        });
        let mut blocks = Vec::new();
        for (definition, (_, anchor)) in definitions {
            let info = self.step_infos.get(definition.id.as_str());
            let mut items = Vec::new();
            if let Some(uri) = &definition.source_reference.uri {
                let place = local_path(folder, uri);
                items.push(vec![Inline::code(
                    match definition.source_reference.location {
                        Some(location) => format!("{place}:{}", location.line),
                        None => place,
                    },
                )]);
            }
            if let Some(info) = info.filter(|info| !info.fixtures.is_empty()) {
                let fixtures = info
                    .fixtures
                    .iter()
                    .map(|name| {
                        match self
                            .fixture(name, folder)
                            .and_then(|fixture| self.fixture_page_of(fixture))
                        {
                            Some(page) => vec![Inline::link(
                                vec![Inline::code(name)],
                                Target::page(page, None),
                            )],
                            None => vec![Inline::code(name)],
                        }
                    })
                    .collect();
                items.push(joined("fixtures:", fixtures));
            }
            blocks.push(Block::Definition {
                id: anchor.clone(),
                keyword: info.map_or("Step", |info| info.keyword.as_str()).to_owned(),
                expression: definition.pattern.source.clone(),
                meta: items,
                doc: info.and_then(|info| info.doc.clone()),
            });
            if let (Some(uri), Some(location)) = (
                &definition.source_reference.uri,
                definition.source_reference.location,
            ) {
                blocks.extend(self.implementation(uri, location.line));
            }
        }
        Page {
            id: id.to_owned(),
            title: "Step definitions".into(),
            kind: PageKind::Steps,
            source: None,
            blocks,
        }
    }

    fn fixture_page(&self, fixture: &FixtureInfo, id: &str) -> Page {
        let mut items = vec![vec![Inline::text("fixture")]];
        if let Some(path) = &fixture.path {
            items.push(vec![Inline::code(path.as_str())]);
        }
        if let Some(scope) = &fixture.scope {
            items.push(vec![
                Inline::text(format!("lives {} (scope ", lifetime(scope))),
                Inline::code(scope),
                Inline::text(")"),
            ]);
        }
        let mut blocks = vec![meta(items)];
        if let Some(doc) = &fixture.doc {
            blocks.push(markdown(doc));
        }
        if let (Some(path), Some(line)) = (&fixture.path, fixture.line) {
            blocks.extend(self.implementation(path.as_str(), line));
        }
        let folder = fixture.path.as_ref().map_or_else(Utf8PathBuf::new, |path| {
            self.definition_folder(path.as_str())
        });
        if !fixture.uses.is_empty() {
            blocks.push(section("built-from", "Built from"));
            let mut seen = vec![fixture.name.clone()];
            blocks.push(Block::Fixtures {
                items: fixture
                    .uses
                    .iter()
                    .map(|name| self.fixture_line(name, &folder, &mut seen))
                    .collect(),
            });
        }
        let mut users = Vec::new();
        for feature in &self.features {
            if self.fixtures_of(feature).contains(&fixture.name) {
                users.push(Entry {
                    title: link(&feature.title, Target::page(&feature.id, None)),
                    summary: self.area_of(&feature.folder).map(|area| area.title.clone()),
                });
            }
        }
        for (other, other_id) in &self.fixture_pages {
            if other.uses.contains(&fixture.name) {
                users.push(Entry {
                    title: vec![Inline::link(
                        vec![Inline::code(&other.name)],
                        Target::page(other_id, None),
                    )],
                    summary: Some("a fixture built on it".into()),
                });
            }
        }
        // In file order, so the page is the same from one run to the next.
        let mut places: Vec<(&&str, &(String, String))> = self.step_places.iter().collect();
        places.sort_by_key(|(key, _)| {
            self.step_definitions.get(**key).map(|definition| {
                (
                    definition.source_reference.uri.clone().unwrap_or_default(),
                    definition
                        .source_reference
                        .location
                        .map_or(0, |location| location.line),
                )
            })
        });
        for (key, (page, anchor)) in places {
            let Some(info) = self.step_infos.get(key) else {
                continue;
            };
            if info.fixtures.contains(&fixture.name) {
                let expression = self
                    .step_definitions
                    .get(key)
                    .map_or_default(|definition| definition.pattern.source.clone());
                users.push(Entry {
                    title: vec![Inline::link(
                        vec![
                            Inline::text(format!("{} ", info.keyword)),
                            Inline::code(expression),
                        ],
                        Target::page(page, Some(anchor.clone())),
                    )],
                    summary: Some("a step definition".into()),
                });
            }
        }
        if !users.is_empty() {
            blocks.push(section("used-by", "Used by"));
            blocks.push(Block::Entries { items: users });
        }
        Page {
            id: id.to_owned(),
            title: fixture.name.clone(),
            kind: PageKind::Fixture,
            source: fixture.path.as_ref().map(ToString::to_string),
            blocks,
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
        blocks.push(section("api", "API"));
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
        let replaced: Vec<Vec<Inline>> = self
            .records
            .iter()
            .filter(|other| other.status == Status::SupersededBy(record.number))
            .map(|other| self.record_link(other.number))
            .collect();
        if !replaced.is_empty() {
            items.push(joined("supersedes", replaced));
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
                title: link(
                    record_heading(record),
                    Target::page(record_id(self.project, record), None),
                ),
                meta: self.status_line(record),
                summary: record.chosen_option.clone(),
                superseded: record.is_superseded(),
            })
            .collect();
        Page {
            id: decisions_id(self.project),
            title: "Decisions".into(),
            kind: PageKind::Decisions,
            source: Some(self.project.configuration.decisions.to_string()),
            blocks,
        }
    }

    fn record_page(&self, record: &Record) -> Page {
        let mut blocks = vec![
            meta(self.status_line(record)),
            markdown(split_title(&record.body).1),
        ];
        let tag = format!("@adr-{:04}", record.number);
        let mut shown = Vec::new();
        for feature in &self.features {
            let Some(it) = &feature.document.feature else {
                continue;
            };
            let mut scenarios = Vec::new();
            for child in &it.children {
                if let Some(scenario) = &child.scenario {
                    scenarios.push(scenario);
                }
                if let Some(rule) = &child.rule {
                    scenarios.extend(
                        rule.children
                            .iter()
                            .filter_map(|child| child.scenario.as_ref()),
                    );
                }
            }
            let items: Vec<Vec<Inline>> = scenarios
                .iter()
                .filter(|scenario| {
                    self.pickles_of(scenario)
                        .iter()
                        .any(|pickle| pickle.tags.iter().any(|candidate| candidate.name == tag))
                })
                .map(|scenario| {
                    link(
                        &scenario.name,
                        Target::page(&feature.id, Some(feature.anchors[&scenario.id].clone())),
                    )
                })
                .collect();
            if !items.is_empty() {
                shown.push(heading(
                    3,
                    slug(&format!("shown-by-{}", feature.title)),
                    link(&feature.title, Target::page(&feature.id, None)),
                    false,
                ));
                shown.push(Block::Links { items });
            }
        }
        // Shown only when a scenario carries the tag: a superseded record has none.
        if !shown.is_empty() {
            blocks.push(section("shown-by", "Shown by"));
            blocks.extend(shown);
        }
        Page {
            id: record_id(self.project, record),
            title: record_heading(record),
            kind: PageKind::Decision,
            source: Some(record.path.to_string()),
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
                        && (page.id == without_extension(entry.as_str())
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
        let features = |folder: &Utf8Path| -> Vec<NavItem> {
            self.features_of(folder)
                .iter()
                .map(|feature| NavItem::page(&feature.title, &feature.id))
                .collect()
        };
        let entries: Vec<NavItem> = self
            .areas
            .iter()
            .filter(|area| area.entry.is_some())
            .map(|area| {
                let mut item = NavItem::page(&area.title, &area.id);
                item.children = features(&area.folder);
                item
            })
            .collect();
        if !entries.is_empty() {
            let mut item = NavItem::page("What it does", format!("{WHAT_IT_DOES}/index"));
            item.children = entries;
            if self.by_tag {
                item.children
                    .push(NavItem::page("By tag", self.by_tag_id()));
            }
            nav.push(item);
        }
        if self.areas.iter().any(|area| area.entry.is_none()) {
            let mut item = NavItem::page("How it's built", format!("{HOW_ITS_BUILT}/index"));
            item.children = self.area_tree(None, &features);
            if !self.areas.iter().any(|area| area.entry.is_some()) && self.by_tag {
                item.children
                    .push(NavItem::page("By tag", self.by_tag_id()));
            }
            nav.push(item);
        }
        nav.push(self.reference_nav());
        if !self.records.is_empty() {
            nav.push(NavItem::page("Decisions", decisions_id(self.project)));
        }
        nav.push(NavItem::page("About these docs", "about"));
        nav
    }

    fn reference_nav(&self) -> NavItem {
        let mut reference = NavItem::page("Code reference", format!("{REFERENCE}/index"));
        let folders = self.code_folders();
        let steps_item = |folder: &Utf8Path| {
            self.step_pages
                .get(folder)
                .map(|id| NavItem::page("Step definitions", id))
        };
        reference.children = nest_folders(&folders, None, &|folder| {
            let title = self
                .area_of(folder)
                .map_or_else(|| folder.to_string(), |area| area.title.clone());
            let mut item = NavItem::page(title, Self::code_id(folder));
            item.children.extend(steps_item(folder));
            item
        });
        for (folder, id) in &self.step_pages {
            if !folders.contains(folder) {
                let title = shown_path(folder).map_or_else(
                    || "Step definitions".into(),
                    |path| format!("Step definitions of {path}"),
                );
                reference.children.push(NavItem::page(title, id));
            }
        }
        if !self.fixture_pages.is_empty() {
            reference.children.push(NavItem::section(
                "Fixtures",
                self.fixture_pages
                    .iter()
                    .map(|(fixture, id)| NavItem::page(&fixture.name, id))
                    .collect(),
            ));
        }
        reference
    }

    fn area_tree(
        &self,
        parent: Option<&Utf8Path>,
        features: &dyn Fn(&Utf8Path) -> Vec<NavItem>,
    ) -> Vec<NavItem> {
        self.children_of(parent)
            .iter()
            .map(|area| {
                let mut item = NavItem::page(&area.title, &area.id);
                item.children = features(&area.folder);
                item.children
                    .extend(self.area_tree(Some(&area.folder), features));
                item
            })
            .collect()
    }
}

/// Folders nested as they are on disk: each under the nearest listed folder above it.
fn nest_folders(
    folders: &[Utf8PathBuf],
    parent: Option<&Utf8Path>,
    item: &dyn Fn(&Utf8Path) -> NavItem,
) -> Vec<NavItem> {
    folders
        .iter()
        .filter(|folder| {
            let above = folders
                .iter()
                .filter(|other| other != folder && folder.starts_with(other))
                .max_by_key(|other| other.as_str().len())
                .map(Utf8PathBuf::as_path);
            above == parent
        })
        .map(|folder| {
            let mut node = item(folder);
            node.children
                .extend(nest_folders(folders, Some(folder), item));
            node
        })
        .collect()
}

/// What this documentation is and where each part comes from: the same on every site.
fn about_page(generated: &Generated) -> Page {
    let version = match &generated.commit {
        Some(commit) => format!("Generated on {}, from commit `{commit}`.", generated.date),
        None => format!("Generated on {}.", generated.date),
    };
    let text = format!(
        "This site is generated by [Kanon]({KANON_SITE}) from the project's code, its scenarios \
         and its decision records, after a run in which every scenario passed. It cannot \
         describe behaviour the code does not have.

## How to read it

- **What it does**: the system seen from outside: each entry point, and what it lets people \
and programs do.
- **How it's built**: the system seen from inside: the areas it is made of, each tested on \
its own.
- **Features**: each states its rules, then shows them with scenarios, concrete examples run \
as tests.
- **Code reference**: each folder's API, its step definitions and its fixtures, for people \
working on the code.
- **Decisions**: why the system works this way, each decision with the scenarios that show it.

## Where each part comes from

- **Home and area introductions**: the project's README files, as written.
- **Features and scenarios**: the `.feature` files beside the code, run by the project's test \
runner.
- **How it's tested**: the doc comments of the fixtures the scenarios use.
- **Code reference**: the code's doc comments.
- **Decisions**: the records in the project's decisions folder, linked to scenarios by \
`@adr-` tags.

## This version

{version}

## Learn more

[What Kanon is and why]({KANON_SITE})."
    );
    Page {
        id: "about".into(),
        title: "About these docs".into(),
        kind: PageKind::About,
        source: None,
        blocks: vec![markdown(text)],
    }
}

/// Today, `YYYY-MM-DD`, or the day `SOURCE_DATE_EPOCH` names, for reproducible builds.
fn today() -> String {
    let seconds = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_secs())
        });
    let (year, month, day) = civil_date(seconds / 86_400);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The calendar date of a day counted from 1970-01-01 (Howard Hinnant's algorithm).
fn civil_date(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// The commit checked out in the Git repository holding `root`, shortened as Git shows it.
fn commit(root: &Utf8Path) -> Option<String> {
    let mut git = root
        .ancestors()
        .map(|folder| folder.join(".git"))
        .find(|candidate| candidate.exists())?;
    // A submodule or a worktree has a `.git` file pointing at its Git folder.
    if git.is_file() {
        let pointer = fs::read_to_string(&git).ok()?;
        let target = pointer.trim().strip_prefix("gitdir:")?.trim();
        git = git.parent()?.join(target);
    }
    let head = fs::read_to_string(git.join("HEAD")).ok()?;
    let head = head.trim();
    let hash = match head.strip_prefix("ref:") {
        Some(name) => {
            let name = name.trim();
            match fs::read_to_string(git.join(name)) {
                Ok(text) => text.trim().to_owned(),
                Err(_) => fs::read_to_string(git.join("packed-refs"))
                    .ok()?
                    .lines()
                    .find_map(|line| {
                        line.strip_suffix(name)?
                            .split_whitespace()
                            .next()
                            .map(str::to_owned)
                    })?,
            }
        }
        None => head.to_owned(),
    };
    (hash.len() >= 7 && hash.chars().all(|char| char.is_ascii_hexdigit()))
        .then(|| hash[..7].to_owned())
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

    #[test]
    fn first_sentences() {
        assert_eq!(
            first_sentence("# Title\n\nLends [books](a.md) to members. Then more.\n\nNext."),
            Some("Lends books to members.".into())
        );
        assert_eq!(
            first_sentence("Version 1.2 is out"),
            Some("Version 1.2 is out".into())
        );
        assert_eq!(first_sentence("```\ncode\n```\n"), None);
    }

    #[test]
    fn dates() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(20_789), (2026, 12, 2));
    }
}
