//! Arranges the Markdown pages: Home, custom documents, Reference (entry points and the
//! Code reference), and Decisions. The navigation is written as `SUMMARY.md` for
//! mkdocs-literate-nav, the way the mkdocstrings recipe builds it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::{self, Write as _};
use std::fs;
use std::io;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{EntryPoint, Folder, Language, Level, Project};
use kanon_decisions::{Record, Status};
use kanon_gherkin::{
    Feature, GherkinDocument, Pickle, PickleStep, Scenario, Step, StepDefinition, TestStep,
};
use kanon_imports::ImportGraph;
use regex::Regex;

use crate::links;
use crate::markdown::{Ids, code, escape, relative, slug, url_relative, with_class};
use crate::run::{FixtureInfo, Run, StepInfo};

/// One generated file, relative to the output folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub path: Utf8PathBuf,
    pub markdown: String,
}

#[derive(Debug)]
pub enum PagesError {
    /// Pages come only from a run in which every scenario passed.
    RunNotPassed,
    /// The output folder holds files Kanon did not write.
    NotGenerated(Utf8PathBuf),
    Io(Utf8PathBuf, io::Error),
}

impl fmt::Display for PagesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RunNotPassed => {
                f.write_str("pages are written only after a run in which every scenario passed")
            }
            Self::NotGenerated(path) => write!(
                f,
                "{path} holds files Kanon did not write: choose an empty folder for [docs] output"
            ),
            Self::Io(path, error) => write!(f, "{path}: {error}"),
        }
    }
}

impl std::error::Error for PagesError {}

/// Marks an output folder as Kanon's, so it can be rewritten. `MkDocs` skips dotfiles.
const MARKER: &str = ".kanon";

const DECISIONS_PAGE: &str = "docs/decisions/index.md";

/// The look of Kanon's classes under `MkDocs` Material.
const STYLESHEET: &str = include_str!("kanon.css");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    EntryPoint(&'a EntryPoint),
    Folder,
}

struct PageInfo<'a> {
    folder: Utf8PathBuf,
    path: Utf8PathBuf,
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
    placeholder: Regex,
}

/// Builds every page from a passing run.
pub fn build(
    project: &Project,
    records: &[Record],
    graph: &ImportGraph,
    run: &Run,
) -> Result<Vec<Page>, PagesError> {
    if !run.passed() {
        return Err(PagesError::RunNotPassed);
    }
    let folders = project.folders();
    let edges = graph.folder_edges(project);
    let mut pages = Vec::new();
    for entry in &project.configuration.entry_points {
        pages.push(PageInfo {
            folder: entry.path.clone(),
            path: entry.path.join("index.md"),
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
            path: path.join("index.md"),
            title: folder_title(project, folder),
            kind: Kind::Folder,
        });
    }
    let messages = &run.messages;
    let context = Context {
        project,
        run,
        records,
        folders,
        edges,
        pages,
        test_steps: messages
            .test_cases
            .iter()
            .flat_map(|case| &case.test_steps)
            .filter_map(|step| Some((step.pickle_step_id.as_deref()?, step)))
            .collect(),
        step_definitions: messages
            .step_definitions
            .iter()
            .map(|definition| (definition.id.as_str(), definition))
            .collect(),
        step_infos: run
            .steps
            .iter()
            .map(|info| (info.step_definition_id.as_str(), info))
            .collect(),
        // A `<column>` placeholder, as it reads once the step text is escaped.
        placeholder: Regex::new(r"\\<([^<>\\]+)\\>").expect("valid pattern"),
    };
    let mut output = Vec::new();
    output.push(Page {
        path: "index.md".into(),
        markdown: home(project),
    });
    for document in custom_documents(project) {
        let markdown = fs::read_to_string(project.root.join(&document))
            .map_err(|error| PagesError::Io(document.clone(), error))?;
        output.push(Page {
            path: document,
            markdown,
        });
    }
    for page in &context.pages {
        output.push(Page {
            path: page.path.clone(),
            markdown: context.code_page(page),
        });
    }
    // A project with no decision records gets no Decisions section.
    if !records.is_empty() {
        output.push(Page {
            path: DECISIONS_PAGE.into(),
            markdown: context.decisions_index(),
        });
    }
    for record in records {
        output.push(Page {
            path: record_page(record),
            markdown: context.record_page(record),
        });
    }
    output.push(Page {
        path: "SUMMARY.md".into(),
        markdown: context.summary(),
    });
    output.push(Page {
        path: "kanon.css".into(),
        markdown: STYLESHEET.to_owned(),
    });
    Ok(output)
}

/// Writes the pages to the configured output folder, replacing what Kanon wrote there before.
pub fn write(project: &Project, pages: &[Page]) -> Result<(), PagesError> {
    let output = project.root.join(&project.configuration.docs.output);
    let io = |path: &Utf8Path| {
        let path = path.to_owned();
        move |error| PagesError::Io(path, error)
    };
    if output.exists() {
        let empty = fs::read_dir(&output).map_err(io(&output))?.next().is_none();
        if !empty && !output.join(MARKER).exists() {
            return Err(PagesError::NotGenerated(
                project.configuration.docs.output.clone(),
            ));
        }
        fs::remove_dir_all(&output).map_err(io(&output))?;
    }
    fs::create_dir_all(&output).map_err(io(&output))?;
    fs::write(output.join(MARKER), "").map_err(io(&output))?;
    for page in pages {
        let path = output.join(&page.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io(parent))?;
        }
        fs::write(&path, &page.markdown).map_err(io(&path))?;
    }
    Ok(())
}

fn home(project: &Project) -> String {
    let index = project.root.join("docs/index.md");
    let readme = project.root.join("README.md");
    fs::read_to_string(index)
        .or_else(|_| fs::read_to_string(readme))
        .unwrap_or_default()
}

fn custom_documents(project: &Project) -> Vec<Utf8PathBuf> {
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
                && !document.starts_with(kanon_configuration::DECISIONS_FOLDER)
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

fn document_title(project: &Project, document: &Utf8Path) -> String {
    fs::read_to_string(project.root.join(document))
        .ok()
        .and_then(|text| split_title(&text).0)
        .unwrap_or_else(|| document.file_stem().unwrap_or(document.as_str()).to_owned())
}

fn record_page(record: &Record) -> Utf8PathBuf {
    Utf8PathBuf::from("docs/decisions").join(record.path.file_name().unwrap_or("record.md"))
}

fn record_heading(record: &Record) -> String {
    format!("{:04} {}", record.number, record.title)
}

/// A step's text with its matched values in bold.
fn with_values(text: &str, arguments: &[(usize, String)]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut position = 0;
    let mut sorted: Vec<&(usize, String)> = arguments.iter().collect();
    sorted.sort_by_key(|(start, _)| *start);
    for (start, value) in sorted {
        let length = value.chars().count();
        let found: String = chars.iter().skip(*start).take(length).collect();
        if *start < position || found != *value {
            continue;
        }
        out.push_str(&escape(&chars[position..*start].iter().collect::<String>()));
        let _ = write!(out, "**{}**", escape(value));
        position = start + length;
    }
    out.push_str(&escape(
        &chars[position.min(chars.len())..]
            .iter()
            .collect::<String>(),
    ));
    out
}

fn arguments(test_step: Option<&TestStep>) -> Vec<(usize, String)> {
    test_step
        .and_then(|step| step.step_match_arguments_lists.as_ref())
        .and_then(|lists| lists.first())
        .map_or_default(|list| {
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
    fn page_of(&self, folder: &Utf8Path) -> Option<&PageInfo<'a>> {
        self.pages.iter().find(|page| page.folder == folder)
    }

    fn page_link(&self, from: &Utf8Path, folder: &Utf8Path) -> String {
        match self.page_of(folder) {
            Some(page) => format!("[{}]({})", escape(&page.title), relative(from, &page.path)),
            None => code(&format!("{folder}/")),
        }
    }

    fn record_link(&self, from: &Utf8Path, number: u32) -> String {
        match self.records.iter().find(|record| record.number == number) {
            Some(record) => format!(
                "[{}]({})",
                record.label(),
                relative(from, &record_page(record))
            ),
            None => format!("ADR-{number:04}"),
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

    fn code_page(&self, page: &PageInfo<'_>) -> String {
        let folder = self.folders.get(&page.folder).cloned().unwrap_or_default();
        let mut out = format!("# {}\n\n", escape(&page.title));
        out.push_str(&with_class(&self.meta_line(page), "kanon-meta"));
        let introduction = match &folder.readme {
            Some(readme) => fs::read_to_string(self.project.root.join(readme))
                .map_or_default(|text| split_title(&text).1),
            None => {
                kanon_imports::folder_doc_comment(self.project, &page.folder).unwrap_or_default()
            }
        };
        if !introduction.is_empty() {
            let _ = write!(out, "{introduction}\n\n");
        }
        let mut used = Used::default();
        let mut ids = Ids::default();
        for reserved in ["steps", "fixtures", "api"] {
            ids.unique(reserved);
        }
        for uri in &folder.features {
            if let Some(document) = self.run.messages.document(uri.as_str()) {
                self.feature_section(&mut out, page, document, &mut ids, &mut used);
            }
        }
        self.steps_section(&mut out, page, &mut used);
        self.api_section(&mut out, &folder);
        out
    }

    fn meta_line(&self, page: &PageInfo<'_>) -> String {
        let mut parts = vec![code(&format!("{}/", page.folder))];
        let reaches: Vec<String> = self
            .edges
            .get(&page.folder)
            .into_iter()
            .flatten()
            .map(|target| self.page_link(&page.path, target))
            .collect();
        if !reaches.is_empty() {
            parts.push(format!("reaches {}", reaches.join(", ")));
        }
        let reached_from: Vec<String> = self
            .edges
            .iter()
            .filter(|(_, targets)| targets.contains(&page.folder))
            .map(|(source, _)| self.page_link(&page.path, source))
            .collect();
        if !reached_from.is_empty() {
            parts.push(format!("reached from {}", reached_from.join(", ")));
        }
        if let Kind::EntryPoint(EntryPoint {
            interface_docs: Some(docs),
            ..
        }) = page.kind
        {
            let is_link = docs.starts_with("http://")
                || docs.starts_with("https://")
                || docs.starts_with('/');
            parts.push(if is_link {
                format!("[{}]({docs})", escape(docs))
            } else {
                code(docs)
            });
        }
        parts.join(" · ")
    }

    fn feature_section(
        &self,
        out: &mut String,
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
        let _ = write!(out, "## {} {{: #{id} }}\n\n", escape(&feature.name));
        let mut meta = Vec::new();
        let level = Self::level_name(page, self.feature_level(&uri));
        if matches!(page.kind, Kind::Folder) && !level.is_empty() {
            meta.push(level.to_owned());
        }
        meta.push(code(Utf8Path::new(&uri).file_name().unwrap_or(&uri)));
        for tag in &feature.tags {
            if let Some(number) = tag
                .name
                .strip_prefix("@adr-")
                .and_then(|digits| digits.parse::<u32>().ok())
            {
                meta.push(self.record_link(&page.path, number));
            }
        }
        out.push_str(&with_class(&meta.join(" · "), "kanon-meta"));
        self.feature_children(out, feature, ids, used);
    }

    fn feature_children(
        &self,
        out: &mut String,
        feature: &Feature,
        ids: &mut Ids,
        used: &mut Used,
    ) {
        for child in &feature.children {
            if let Some(background) = &child.background {
                self.background(out, &background.keyword, &background.steps, used);
            }
            if let Some(scenario) = &child.scenario {
                self.scenario(out, scenario, 3, ids, used);
            }
            if let Some(rule) = &child.rule {
                let id = ids.unique(&format!("rule-{}", slug(&rule.name)));
                let _ = write!(
                    out,
                    "### {}: {} {{: #{id} }}\n\n",
                    escape(&rule.keyword),
                    escape(&rule.name)
                );
                for rule_child in &rule.children {
                    if let Some(background) = &rule_child.background {
                        self.background(out, &background.keyword, &background.steps, used);
                    }
                    if let Some(scenario) = &rule_child.scenario {
                        self.scenario(out, scenario, 4, ids, used);
                    }
                }
            }
        }
    }

    fn background(&self, out: &mut String, keyword: &str, steps: &[Step], used: &mut Used) {
        out.push_str(&with_class(&escape(keyword), "kanon-label"));
        for step in steps {
            let pickle_step = self
                .run
                .messages
                .pickles
                .iter()
                .flat_map(|pickle| &pickle.steps)
                .find(|candidate| candidate.ast_node_ids.first() == Some(&step.id));
            out.push_str(&self.step_item(&step.keyword, step, pickle_step, false, used));
        }
        out.push('\n');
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
        out: &mut String,
        scenario: &Scenario,
        depth: usize,
        ids: &mut Ids,
        used: &mut Used,
    ) {
        let id = ids.unique(&slug(&scenario.name));
        // HTML, so the table of contents lists features and rules but not scenarios.
        let _ = write!(
            out,
            "<h{depth} id=\"{id}\">{}</h{depth}>\n\n",
            html(&scenario.name)
        );
        let pickles = self.pickles_of(scenario);
        let own_step = |pickle_step: &PickleStep| {
            scenario
                .steps
                .iter()
                .find(|step| pickle_step.ast_node_ids.first() == Some(&step.id))
        };
        if scenario.examples.is_empty() {
            if let Some(pickle) = pickles.first() {
                for pickle_step in &pickle.steps {
                    if let Some(step) = own_step(pickle_step) {
                        out.push_str(&self.step_item(
                            &step.keyword,
                            step,
                            Some(pickle_step),
                            false,
                            used,
                        ));
                    }
                }
            }
            out.push('\n');
            return;
        }
        for step in &scenario.steps {
            let pickle_step = pickles.first().and_then(|pickle| {
                pickle
                    .steps
                    .iter()
                    .find(|candidate| candidate.ast_node_ids.first() == Some(&step.id))
            });
            out.push_str(&self.step_item(&step.keyword, step, pickle_step, true, used));
        }
        out.push('\n');
        for examples in &scenario.examples {
            let title = if examples.name.is_empty() {
                examples.keyword.clone()
            } else {
                format!("{}: {}", examples.keyword, examples.name)
            };
            let _ = write!(out, "??? example \"{}\"\n\n", title.replace('"', "\\\""));
            let mut first = true;
            for row in &examples.table_body {
                let Some(pickle) = pickles
                    .iter()
                    .find(|pickle| pickle.ast_node_ids.get(1) == Some(&row.id))
                else {
                    continue;
                };
                if !first {
                    out.push_str("    <!-- -->\n\n");
                }
                first = false;
                for pickle_step in &pickle.steps {
                    if let Some(step) = own_step(pickle_step) {
                        let item =
                            self.step_item(&step.keyword, step, Some(pickle_step), false, used);
                        let _ = write!(out, "    {item}");
                    }
                }
                out.push('\n');
            }
        }
    }

    /// One step as a list item: its keyword, then its text linked to its definition.
    fn step_item(
        &self,
        keyword: &str,
        step: &Step,
        pickle_step: Option<&PickleStep>,
        outline: bool,
        used: &mut Used,
    ) -> String {
        let test_step = pickle_step
            .and_then(|pickle_step| self.test_steps.get(pickle_step.id.as_str()).copied());
        let text = if outline {
            let escaped = escape(&step.text);
            self.placeholder
                .replace_all(&escaped, "<span class=\"kanon-placeholder\">$1</span>")
                .into_owned()
        } else {
            let text =
                pickle_step.map_or(step.text.as_str(), |pickle_step| pickle_step.text.as_str());
            with_values(text, &arguments(test_step))
        };
        let definition = test_step
            .and_then(|test_step| test_step.step_definition_ids.as_ref())
            .and_then(|ids| ids.first())
            .and_then(|id| self.step_definitions.get(id.as_str()).copied());
        match definition {
            Some(definition) => format!(
                "- **{}** [{text}](#{})\n",
                escape(keyword.trim()),
                used.anchor(definition)
            ),
            None => format!("- **{}** {text}\n", escape(keyword.trim())),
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

    fn steps_section(&self, out: &mut String, page: &PageInfo<'_>, used: &mut Used) {
        if used.steps.is_empty() {
            return;
        }
        let local = |path: &str| local_path(&page.folder, path);
        let mut fixtures: Vec<String> = Vec::new();
        let mut users: HashMap<String, Vec<String>> = HashMap::new();
        out.push_str("## Steps {: #steps }\n\n");
        for id in used.steps.clone() {
            let Some(definition) = self.step_definitions.get(id.as_str()) else {
                continue;
            };
            let info = self.step_infos.get(id.as_str());
            let anchor = used.anchors[&id].clone();
            let keyword = info.map_or("Step", |info| info.keyword.as_str());
            // Written as HTML so the theme's table of contents skips it, as on the reviewed pages.
            let _ = write!(
                out,
                "<h3 id=\"{anchor}\"><span class=\"kanon-keyword\">{}</span> <code>{}</code></h3>\n\n",
                html(keyword),
                html(&definition.pattern.source)
            );
            let mut meta = Vec::new();
            if let Some(uri) = &definition.source_reference.uri {
                let line = definition
                    .source_reference
                    .location
                    .map(|location| location.line);
                meta.push(code(&match line {
                    Some(line) => format!("{}:{line}", local(uri)),
                    None => local(uri),
                }));
            }
            if let Some(info) = info {
                if !info.fixtures.is_empty() {
                    let links: Vec<String> = info
                        .fixtures
                        .iter()
                        .map(|name| format!("[{}](#fixture-{})", escape(name), slug(name)))
                        .collect();
                    meta.push(format!("fixtures: {}", links.join(", ")));
                }
                for name in &info.fixtures {
                    users.entry(name.clone()).or_default().push(anchor.clone());
                    add_with_dependencies(name, &mut fixtures, &|name| {
                        self.fixture(name, &page.folder)
                    });
                }
            }
            if !meta.is_empty() {
                out.push_str(&with_class(&meta.join(" · "), "kanon-meta"));
            }
            if let Some(doc) = info.and_then(|info| info.doc.as_deref()) {
                let _ = write!(out, "{}\n\n", doc.trim());
            }
        }
        self.fixtures_section(out, page, used, fixtures, &users);
    }

    /// The Fixtures section: each fixture the page's steps use, and the fixtures they depend on.
    fn fixtures_section(
        &self,
        out: &mut String,
        page: &PageInfo<'_>,
        used: &Used,
        fixtures: Vec<String>,
        users: &HashMap<String, Vec<String>>,
    ) {
        if fixtures.is_empty() {
            return;
        }
        let local = |path: &str| local_path(&page.folder, path);
        out.push_str("## Fixtures {: #fixtures }\n\n");
        for name in fixtures {
            let _ = write!(
                out,
                "<h3 id=\"fixture-{}\"><span class=\"kanon-keyword\">fixture</span> {}</h3>\n\n",
                slug(&name),
                html(&name)
            );
            let Some(fixture) = self.fixture(&name, &page.folder) else {
                continue;
            };
            if let Some(library) = &fixture.library {
                let mut meta = format!("from {}", escape(library));
                if let Some(docs) = &fixture.library_docs {
                    let _ = write!(meta, " · [{} documentation]({docs})", escape(library));
                }
                out.push_str(&with_class(&meta, "kanon-meta"));
                continue;
            }
            let mut meta = Vec::new();
            if let Some(path) = &fixture.path {
                meta.push(code(&local(path.as_str())));
            }
            if let Some(scope) = &fixture.scope {
                meta.push(format!("scope {}", escape(scope)));
            }
            meta.push(if fixture.uses.is_empty() {
                "uses nothing".to_owned()
            } else {
                format!(
                    "uses {}",
                    fixture
                        .uses
                        .iter()
                        .map(|name| code(name))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            });
            out.push_str(&with_class(&meta.join(" · "), "kanon-meta"));
            if let Some(doc) = &fixture.doc {
                let _ = write!(out, "{}\n\n", doc.trim());
            }
            if let Some(anchors) = users.get(&name) {
                let links: Vec<String> = anchors
                    .iter()
                    .filter_map(|anchor| {
                        let id = used.anchors.iter().find(|(_, value)| *value == anchor)?.0;
                        let definition = self.step_definitions.get(id.as_str())?;
                        Some(format!("[{}](#{anchor})", code(&definition.pattern.source)))
                    })
                    .collect();
                out.push_str(&with_class(
                    &format!("Used by {}", links.join(", ")),
                    "kanon-meta",
                ));
            }
        }
    }

    fn api_section(&self, out: &mut String, folder: &Folder) {
        let known: BTreeSet<&Utf8Path> = self
            .project
            .files
            .iter()
            .map(|file| file.path.as_path())
            .collect();
        let modules: Vec<(String, bool)> = folder
            .code
            .iter()
            .filter(|path| {
                Language::from_extension(path.extension().unwrap_or("")) == Some(Language::Python)
            })
            .filter_map(|path| {
                // The module's name, from the packages above it, as Python finds them.
                let stem = path.file_stem()?;
                let package = stem == "__init__";
                let mut parts: Vec<&str> = if package { Vec::new() } else { vec![stem] };
                let mut folder = path.parent()?;
                while known.contains(folder.join("__init__.py").as_path()) {
                    parts.push(folder.file_name()?);
                    folder = folder.parent()?;
                }
                parts.reverse();
                (!parts.is_empty()).then(|| (parts.join("."), package))
            })
            .collect();
        if modules.iter().all(|(_, package)| *package) {
            return;
        }
        out.push_str("## API {: #api }\n\n");
        // A package's `__init__.py` is left out: its docstring is already the page's
        // introduction, and what it re-exports is documented in its own module.
        for (module, _) in modules.iter().filter(|(_, package)| !package) {
            let _ = write!(
                out,
                "::: {module}\n    options:\n      heading_level: 3\n\n"
            );
        }
    }

    fn decisions_index(&self) -> String {
        let from = Utf8Path::new(DECISIONS_PAGE);
        let mut out = String::from("# Decisions\n\n");
        for record in self.records {
            let link = relative(from, &record_page(record));
            let mut section = format!(
                "## [{}]({link}) {{: #adr-{:04} }}\n\n",
                escape(&record_heading(record)),
                record.number
            );
            section.push_str(&with_class(&self.status_line(from, record), "kanon-meta"));
            if let Some(chosen) = &record.chosen_option {
                let _ = write!(section, "{chosen}\n\n");
            }
            if record.is_superseded() {
                let _ = write!(
                    out,
                    "<div class=\"kanon-superseded\" markdown>\n\n{section}</div>\n\n"
                );
            } else {
                out.push_str(&section);
            }
        }
        out
    }

    /// "Accepted · 2026-12-01", "Superseded by ADR-0008 · …", "Accepted · supersedes ADR-0002 · …".
    fn status_line(&self, from: &Utf8Path, record: &Record) -> String {
        let mut parts = Vec::new();
        match record.status {
            Status::Accepted => parts.push("Accepted".to_owned()),
            Status::SupersededBy(successor) => parts.push(format!(
                "Superseded by {}",
                self.record_link(from, successor)
            )),
        }
        let replaced: Vec<String> = self
            .records
            .iter()
            .filter(|other| other.status == Status::SupersededBy(record.number))
            .map(|other| self.record_link(from, other.number))
            .collect();
        if !replaced.is_empty() {
            parts.push(format!("supersedes {}", replaced.join(", ")));
        }
        parts.push(record.date.clone());
        parts.join(" · ")
    }

    fn record_page(&self, record: &Record) -> String {
        let from = record_page(record);
        let mut out = format!("# {}\n\n", escape(&record_heading(record)));
        out.push_str(&with_class(&self.status_line(&from, record), "kanon-meta"));
        let (_, body) = split_title(&record.body);
        let _ = write!(out, "{body}\n\n");
        let tag = format!("@adr-{:04}", record.number);
        let _ = write!(out, "## Scenarios tagged {tag} {{: #tagged }}\n\n");
        for page in &self.pages {
            let mut items = Vec::new();
            let folder = self.folders.get(&page.folder);
            for uri in folder.map_or_default(|folder| folder.features.as_slice()) {
                let Some(document) = self.run.messages.document(uri.as_str()) else {
                    continue;
                };
                let level = Self::level_name(page, self.feature_level(uri.as_str()));
                let mut ids = Ids::default();
                for reserved in ["steps", "fixtures", "api"] {
                    ids.unique(reserved);
                }
                for (scenario, anchor) in scenario_anchors(document, &mut ids) {
                    let tagged = self
                        .pickles_of(scenario)
                        .iter()
                        .any(|pickle| pickle.tags.iter().any(|candidate| candidate.name == tag));
                    if tagged {
                        let link = format!("{}#{anchor}", relative(&from, &page.path));
                        let level = if level.is_empty() {
                            String::new()
                        } else {
                            format!(" · {level}")
                        };
                        items.push(format!("- [{}]({link}){level}\n", escape(&scenario.name)));
                    }
                }
            }
            if !items.is_empty() {
                let _ = write!(
                    out,
                    "<h3><a href=\"{}\">{}</a></h3>\n\n",
                    html(&url_relative(&from, &page.path)),
                    html(&page.title)
                );
                out.push_str(&items.concat());
                out.push('\n');
            }
        }
        out
    }

    fn summary(&self) -> String {
        let mut out = String::from("* [Home](index.md)\n");
        for folder in &self.project.configuration.docs.include {
            let documents: Vec<Utf8PathBuf> = custom_documents(self.project)
                .into_iter()
                .filter(|document| document.starts_with(folder))
                .collect();
            if documents.is_empty() {
                continue;
            }
            let name = folder.file_name().unwrap_or(folder.as_str());
            let mut label = name.chars();
            let label: String = label
                .next()
                .map_or_default(|first| first.to_uppercase().chain(label).collect());
            let _ = writeln!(out, "* {}", escape(&label));
            for document in documents {
                let _ = writeln!(
                    out,
                    "    * [{}]({document})",
                    escape(&document_title(self.project, &document))
                );
            }
        }
        if !self.pages.is_empty() {
            out.push_str("* Reference\n");
            for page in self
                .pages
                .iter()
                .filter(|page| matches!(page.kind, Kind::EntryPoint(_)))
            {
                let _ = writeln!(out, "    * [{}]({})", escape(&page.title), page.path);
            }
            let folders: Vec<&PageInfo<'_>> = self
                .pages
                .iter()
                .filter(|page| page.kind == Kind::Folder)
                .collect();
            if !folders.is_empty() {
                out.push_str("    * Code reference\n");
                for page in &folders {
                    let depth = folders
                        .iter()
                        .filter(|other| {
                            other.folder != page.folder && page.folder.starts_with(&other.folder)
                        })
                        .count();
                    let _ = writeln!(
                        out,
                        "{}* [{}]({})",
                        "    ".repeat(depth + 2),
                        escape(&page.title),
                        page.path
                    );
                }
            }
        }
        if self.records.is_empty() {
            return out;
        }
        out.push_str("* Decisions\n");
        let _ = writeln!(out, "    * [Index]({DECISIONS_PAGE})");
        for record in self.records {
            let suffix = if record.is_superseded() {
                " (superseded)"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "    * [{}{suffix}]({})",
                escape(&record_heading(record)),
                record_page(record)
            );
        }
        out
    }
}

/// A path shown relative to the page's folder, when it is inside it.
fn local_path(folder: &Utf8Path, path: &str) -> String {
    Utf8Path::new(path)
        .strip_prefix(folder)
        .map_or_else(|_| path.to_owned(), ToString::to_string)
}

/// Escapes text for HTML.
fn html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
