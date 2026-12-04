//! Builds the documentation model from the project's files and a passing run (ADR-0015): Home,
//! custom documents, Entry points, Internals (the other folders), a page
//! per folder with its code, a page per Feature with the step definitions, fixtures and support
//! code its scenarios use, Decisions, and About.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{EntryPoint, Folder, Language, Project};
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
    ApiModule, Block, CodeLink, CodeLinkKind, Entry, FORMAT, Generated, Inline, NavItem, Page,
    PageKind, Site, SourceCode, StepArgument, StepDetail, StepLine, Target,
};
use crate::run::{FixtureInfo, Run, StepInfo};

#[derive(Debug)]
pub enum PagesError {
    /// Pages come only from a run in which every scenario passed.
    RunNotPassed,
    Io(Utf8PathBuf, io::Error),
    /// An entry point's interface command could not run, or failed.
    Interface {
        command: String,
        message: String,
    },
}

impl fmt::Display for PagesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RunNotPassed => {
                f.write_str("pages are written only after a run in which every scenario passed")
            }
            Self::Io(path, error) => write!(f, "{path}: {error}"),
            Self::Interface { command, message } => {
                write!(f, "the interface command `{command}` failed: {message}")
            }
        }
    }
}

impl std::error::Error for PagesError {}

/// The file the model is written to, in the configured output folder.
pub const PAGES_FILE: &str = "pages.json";

/// Kanon's own site, linked from every About page.
const KANON_SITE: &str = "https://mde-pach.github.io/kanon/";

const ENTRY_POINTS: &str = "entry-points";
const INTERNALS: &str = "internals";
const DECISIONS_INDEX: &str = "decisions/index";

/// Where kanon-py documents the step keywords a Python step definition uses.
const KANON_PY_STEPS: &str = "https://mde-pach.github.io/kanon-py/entry-points/steps/";
/// Where kanon-ts documents the step keywords a TypeScript step definition uses.
const KANON_TS_STEPS: &str = "https://mde-pach.github.io/kanon-ts/entry-points/vitest/src/";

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

/// A module of a folder that holds several, and its page.
struct ModulePage {
    folder: Utf8PathBuf,
    id: String,
    title: String,
    /// The module's doc comment.
    intro: Option<String>,
    module: ApiModule,
}

/// A feature file that ran, and where its page is.
struct FeatureInfo<'a> {
    uri: String,
    id: String,
    title: String,
    folder: Utf8PathBuf,
    document: &'a GherkinDocument,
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
    /// The single area holding all others, whose README opens "Internals" instead.
    flattened: Option<Area<'a>>,
    features: Vec<FeatureInfo<'a>>,
    test_steps: HashMap<&'a str, &'a TestStep>,
    step_definitions: HashMap<&'a str, &'a StepDefinition>,
    step_infos: HashMap<&'a str, &'a StepInfo>,
    /// The modules with a page of their own: those of a folder that holds several.
    modules: Vec<ModulePage>,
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
    split_file_entry_points(project, &mut folders);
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
        modules: Vec::new(),
        by_tag: false,
        folders,
    };
    context.find_areas();
    context.find_features();
    context.find_modules();
    context.by_tag = context
        .run
        .messages
        .pickles
        .iter()
        .flat_map(|pickle| &pickle.tags)
        .any(|tag| !tag.name.starts_with("@adr-"));

    let mut site = Site {
        format: FORMAT,
        generated: Generated {
            date: today(),
            commit: commit(&project.root).0,
            commit_url: commit(&project.root).1,
        },
        pages: Vec::new(),
        nav: Vec::new(),
    };
    site.pages = context.pages()?;
    site.pages.push(about_page(Sections {
        entry_points: context.areas.iter().any(|area| area.entry.is_some()),
        internals: context.has_internals(),
        internal_scenarios: context
            .areas
            .iter()
            .any(|area| area.entry.is_none() && !area.features.is_empty()),
        decisions: !records.is_empty(),
        commit: site.generated.commit.is_some(),
    }));
    for page in &mut site.pages {
        page.source_url = page
            .source
            .as_deref()
            .and_then(|source| context.source_url(source, None));
    }
    relink_documents(&mut site);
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

/// The document that opens "Guides": the page a `docs` folder opens with, in `MkDocs`.
const GUIDES_INDEX: &str = "docs/index.md";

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
                && document != GUIDES_INDEX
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

fn record_id(record: &Record) -> String {
    let stem = record.path.file_stem().unwrap_or("record");
    format!("decisions/{stem}")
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

/// A file declared as an entry point, such as a command's module, is documented on its own:
/// its code and the features named after it, as `check.feature` for `check.py`, leave its
/// folder for a unit of their own. Its steps and fixtures stay its folder's, which it shares.
fn split_file_entry_points(project: &Project, folders: &mut BTreeMap<Utf8PathBuf, Folder>) {
    for entry in &project.configuration.entry_points {
        if !project.root.join(&entry.path).is_file() {
            continue;
        }
        let (Some(parent), Some(stem)) = (entry.path.parent(), entry.path.file_stem()) else {
            continue;
        };
        let Some(folder) = folders.get_mut(parent) else {
            continue;
        };
        folder.code.retain(|path| *path != entry.path);
        let (features, rest): (Vec<Utf8PathBuf>, Vec<Utf8PathBuf>) = folder
            .features
            .drain(..)
            .partition(|uri| uri.file_stem() == Some(stem));
        folder.features = rest;
        let test_code = folder.test_code.clone();
        folders.insert(
            entry.path.clone(),
            Folder {
                path: entry.path.clone(),
                code: vec![entry.path.clone()],
                features,
                test_code,
                readme: None,
            },
        );
    }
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

/// A scenario's name as shown: an outline's may name its columns, as its steps do.
fn scenario_title(scenario: &Scenario) -> Vec<Inline> {
    if scenario.examples.is_empty() {
        vec![Inline::text(&scenario.name)]
    } else {
        with_placeholders(&scenario.name)
    }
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

/// Each scenario of a document with its anchor on the Feature's page, in page order.
fn scenario_anchors(document: &GherkinDocument) -> HashMap<String, String> {
    let mut ids = Ids::default();
    for reserved in ["fixtures", "support-code", "background"] {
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
/// A step already shown in the scenario, for the steps after it: the fixtures its step
/// definition returns (pytest-bdd's `target_fixture`), and its anchor.
struct Earlier {
    defines: Vec<String>,
    id: String,
}

/// The steps of one scenario as they are shown, in order, with their anchors.
struct Trail {
    prefix: String,
    count: usize,
    earlier: Vec<Earlier>,
}

impl Trail {
    fn new(prefix: impl Into<String>, earlier: Vec<Earlier>) -> Self {
        Self {
            prefix: prefix.into(),
            count: 0,
            earlier,
        }
    }

    fn next_id(&mut self) -> String {
        self.count += 1;
        format!("{}-step-{}", self.prefix, self.count)
    }
}

/// Fixture names a step definition returns, as pytest-bdd's `target_fixture="name"` declares them.
fn defined_fixtures(code: &str) -> Vec<String> {
    let pattern = Regex::new(r#"target_fixture\s*=\s*["'](\w+)["']"#).expect("valid pattern");
    pattern
        .captures_iter(code)
        .map(|found| found[1].to_owned())
        .collect()
}

/// Whether `name` appears in `code` as a whole word.
fn mentions(code: &str, name: &str) -> bool {
    // A word in a comment or a docstring is not a use of the name.
    let comments =
        Regex::new(r#"(?s)/\*.*?\*/|""".*?"""|'''.*?'''|//[^\n]*|#[^\n]*"#).expect("valid pattern");
    let code = comments.replace_all(code, "");
    let pattern = Regex::new(&format!(r"(^|[^\w$]){}([^\w$]|$)", regex::escape(name)))
        .expect("valid pattern");
    pattern.is_match(&code)
}

/// A declaration's code with only the methods `codes` call, as `.name`, and those the kept
/// methods call on their own object, as `self.name` or `this.name`. Other code of a class, its
/// constructor included, stays; a class none of whose methods `codes` call stays whole, as the
/// code under test may call it.
fn used_methods(declared: &kanon_imports::Declared, codes: &[&str]) -> String {
    let call = |prefix: &str, name: &str| {
        Regex::new(&format!(r"{prefix}\.{}([^\w$]|$)", regex::escape(name))).expect("valid pattern")
    };
    // An instance handed to other code, as an argument, is called by code the page does not
    // show: any of its methods may be, so the class is shown whole.
    let handed = Regex::new(&format!(
        r"[(,{{]\s*(?:[\w$]+\s*[=:]\s*)?(?:new\s+)?{}\(",
        regex::escape(&declared.name)
    ))
    .expect("valid pattern");
    if codes.iter().any(|code| handed.is_match(code)) {
        return declared.code.clone();
    }
    let mut kept: Vec<&kanon_imports::Method> = declared
        .methods
        .iter()
        .filter(|method| {
            let called = call("", &method.name);
            codes.iter().any(|code| called.is_match(code))
        })
        .collect();
    if kept.is_empty() {
        return declared.code.clone();
    }
    loop {
        let more: Vec<&kanon_imports::Method> = declared
            .methods
            .iter()
            .filter(|method| !kept.contains(method))
            .filter(|method| {
                let called = call(r"(self|this)", &method.name);
                kept.iter()
                    .any(|other| called.is_match(&declared.code[other.start..other.end]))
            })
            .collect();
        if more.is_empty() {
            break;
        }
        kept.extend(more);
    }
    let code = &declared.code;
    // Where methods are left out, a comment says so, at their indentation.
    let marker = if declared.language == "python" {
        "# …"
    } else {
        "// …"
    };
    let mut out = String::new();
    let mut at = 0;
    for method in declared
        .methods
        .iter()
        .filter(|method| !kept.contains(method))
    {
        // Whole lines: from the start of the method's first line to the end of its last.
        let start = code[..method.start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end = code[method.end..]
            .find('\n')
            .map_or(code.len(), |index| method.end + index + 1);
        let indent = &code[start..start + code[start..].len() - code[start..].trim_start().len()];
        out.push_str(&code[at..start]);
        out.push_str(indent);
        out.push_str(marker);
        out.push('\n');
        at = end;
    }
    out.push_str(&code[at..]);
    let marker = regex::escape(marker);
    // No comment left heading only methods left out, then one marker for methods left out
    // together.
    let comment = if declared.language == "python" {
        "#"
    } else {
        "//"
    };
    let heading = Regex::new(&format!(
        r"\n[ \t]*{}[^\n]*(\n[ \t]*{}[^\n]*)*\s*\n([ \t]*{marker})",
        regex::escape(comment),
        regex::escape(comment)
    ))
    .expect("valid pattern");
    let out = heading.replace_all(&out, "\n$2");
    let repeated =
        Regex::new(&format!(r"(\n[ \t]*{marker})(\s*\n[ \t]*{marker})+")).expect("valid pattern");
    let out = repeated.replace_all(&out, "$1");
    // The blank lines left where methods were: at most one in a row, and none before a
    // closing brace.
    let blank = Regex::new(r"\n(\s*\n){2,}").expect("valid pattern");
    let out = blank.replace_all(&out, "\n\n");
    let before_brace = Regex::new(r"\n\s*\n(\s*\})").expect("valid pattern");
    before_brace.replace_all(&out, "\n$1").trim_end().to_owned()
}

/// Whether an entry point's `interface_docs` is an address: a URL or an absolute path.
fn is_link(docs: &str) -> bool {
    docs.starts_with("http://") || docs.starts_with("https://") || docs.starts_with('/')
}

/// What an interface command prints, run in the project's folder. It is found as `uv run` and
/// `bun run` find a project's commands: first beside the running interpreter, such as a virtual
/// environment's `bin`, and in `node_modules/.bin`, then on `PATH`.
fn interface_output(root: &Utf8Path, command: &str) -> Result<String, PagesError> {
    let failed = |message: String| PagesError::Interface {
        command: command.to_owned(),
        message,
    };
    let mut path: Vec<std::path::PathBuf> = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
        .into_iter()
        .chain([root.join("node_modules").join(".bin").into_std_path_buf()])
        .collect();
    path.extend(
        std::env::var_os("PATH")
            .map_or_else(Vec::new, |paths| std::env::split_paths(&paths).collect()),
    );
    let joined = std::env::join_paths(path).map_err(|error| failed(error.to_string()))?;
    let (shell, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let output = std::process::Command::new(shell)
        .args([flag, command])
        .current_dir(root)
        .env("PATH", joined)
        .output()
        .map_err(|error| failed(error.to_string()))?;
    if !output.status.success() {
        return Err(failed(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

/// The anchor of a fixture shown at the end of a Feature's page.
fn fixture_anchor(name: &str) -> String {
    format!("fixture-{}", slug(name))
}

/// The anchor of support code shown at the end of a Feature's page.
fn support_anchor(name: &str) -> String {
    // Below the section's own `support-code`, so a function named `code` keeps its own anchor.
    format!("support-code-{}", slug(name))
}

impl<'a> Context<'a> {
    /// Every page, in the order the model lists them.
    fn pages(&self) -> Result<Vec<Page>, PagesError> {
        let mut pages = Vec::new();
        pages.push(self.home()?);
        if self.project.root.join(GUIDES_INDEX).is_file() {
            let mut index = self.document(Utf8Path::new(GUIDES_INDEX))?;
            index.id = "guides/index".into();
            pages.push(index);
        }
        for document in custom_documents(self.project) {
            pages.push(self.document(&document)?);
        }
        if self.areas.iter().any(|area| area.entry.is_some()) {
            pages.push(self.entry_points());
        }
        if self.has_internals() {
            pages.push(self.internals());
        }
        for area in &self.areas {
            pages.push(self.area_page(area)?);
        }
        for feature in &self.features {
            pages.push(self.feature_page(feature));
        }
        for module in &self.modules {
            pages.push(Self::module_page(module));
        }
        if self.by_tag {
            pages.push(self.by_tag_page());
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
        // A file opens with its doc comment.
        if self.is_file(folder) {
            let intro = kanon_imports::module_doc_comment(self.project, folder).unwrap_or_default();
            return (intro, None, None);
        }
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

    /// Whether a unit is a file, declared as an entry point, rather than a folder.
    fn is_file(&self, path: &Utf8Path) -> bool {
        self.project.root.join(path).is_file()
    }

    /// Whether the site has an Internals section: a folder other than an entry point, or the
    /// package folder that opens the section.
    fn has_internals(&self) -> bool {
        self.flattened.is_some() || self.areas.iter().any(|area| area.entry.is_none())
    }

    /// Whether a folder has Features of its own.
    fn has_features(&self, folder: &Utf8Path) -> bool {
        self.folders
            .get(folder)
            .is_some_and(|folder| !folder.features.is_empty())
    }

    /// The entry points, then every folder with code or scenarios and every folder with a
    /// README above them, nested as the folders are.
    fn find_areas(&mut self) {
        let root = |path: &Utf8Path| path.as_str().is_empty() || path == ".";
        for entry in &self.project.configuration.entry_points {
            let (intro, _, readme) = self.folder_intro(&entry.path);
            self.areas.push(Area {
                id: String::new(),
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
                id: String::new(),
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
        // A single folder holding all the others, with no Features of its own, such as the
        // project's package, opens "Internals" with its README rather than being a page.
        let tops: Vec<usize> = self
            .areas
            .iter()
            .enumerate()
            .filter(|(_, area)| area.entry.is_none() && area.parent.is_none())
            .map(|(index, _)| index)
            .collect();
        if let [only] = tops[..] {
            let area = &self.areas[only];
            // It holds every other folder, entry points included, as a package holds them.
            let others = self
                .areas
                .iter()
                .filter(|other| other.folder != area.folder);
            let holds_all = others
                .clone()
                .all(|other| other.folder.starts_with(&area.folder));
            let has_children = others.count() > 0;
            if !self.has_features(&area.folder) && holds_all && has_children {
                let flattened = self.areas.remove(only);
                for other in &mut self.areas {
                    if other.parent.as_ref() == Some(&flattened.folder) {
                        other.parent = None;
                    }
                }
                self.flattened = Some(flattened);
            }
        }
        self.merge_lone_areas();
        self.set_addresses();
    }

    /// Each area's address: its section, then its path below the folder "Internals" opens with:
    /// `internals/loans/`.
    fn set_addresses(&mut self) {
        for index in 0..self.areas.len() {
            let section = if self.areas[index].entry.is_some() {
                ENTRY_POINTS
            } else {
                INTERNALS
            };
            // A file's address is its path without the extension, as a folder's would be.
            let folder = &self.areas[index].folder;
            let shown = if self.is_file(folder) {
                self.shown_folder(&folder.with_extension(""))
            } else {
                self.shown_folder(folder)
            };
            self.areas[index].id = format!("{section}/{shown}/index");
        }
    }

    /// A folder's path in the site's addresses: below the folder "Internals" opens with, or
    /// else below the project's source folder, which no reader looks for.
    fn shown_folder(&self, folder: &Utf8Path) -> String {
        let below = |base: &Utf8Path| {
            folder
                .strip_prefix(base)
                .ok()
                .filter(|rest| !rest.as_str().is_empty())
                .map(ToString::to_string)
        };
        self.flattened
            .as_ref()
            .and_then(|flattened| below(&flattened.folder))
            .or_else(|| below(&self.project.configuration.source))
            .unwrap_or_else(|| folder.to_string())
    }

    /// A folder holding only a README and a single area is shown as that area.
    fn merge_lone_areas(&mut self) {
        loop {
            let alone = self.areas.iter().position(|area| {
                let own = self
                    .folders
                    .get(&area.folder)
                    .is_some_and(|folder| !folder.code.is_empty() || !folder.features.is_empty());
                let children = self
                    .areas
                    .iter()
                    .filter(|other| other.parent.as_ref() == Some(&area.folder))
                    .count();
                area.entry.is_none() && !own && children == 1
            });
            let Some(index) = alone else {
                break;
            };
            let removed = self.areas.remove(index);
            for other in &mut self.areas {
                if other.parent.as_ref() == Some(&removed.folder) {
                    other.parent.clone_from(&removed.parent);
                }
            }
        }
    }

    /// A folder holding several modules gives each one other than its package's own a page,
    /// below the folder's: a module is a unit of code as a folder is.
    fn find_modules(&mut self) {
        let mut places: Vec<(Utf8PathBuf, String)> = self
            .areas
            .iter()
            .map(|area| {
                (
                    area.folder.clone(),
                    area.id.trim_end_matches("/index").to_owned(),
                )
            })
            .collect();
        if let Some(flattened) = &self.flattened {
            places.push((flattened.folder.clone(), INTERNALS.to_owned()));
        }
        let mut found = Vec::new();
        for (folder, place) in places {
            let Some(code) = self.folders.get(&folder) else {
                continue;
            };
            let modules = self.modules_of(code);
            if modules.len() < 2 {
                continue;
            }
            // Its Features and folders keep their addresses.
            let mut ids = Ids::default();
            for taken in self
                .features
                .iter()
                .map(|feature| feature.id.as_str())
                .chain(
                    self.areas
                        .iter()
                        .map(|area| area.id.trim_end_matches("/index")),
                )
            {
                if let Some(name) = taken.strip_prefix(&format!("{place}/")) {
                    ids.unique(name.split('/').next().unwrap_or(name));
                }
            }
            for module in modules {
                let path = Utf8Path::new(&module.path);
                let stem = path.file_stem().unwrap_or(module.path.as_str()).to_owned();
                if matches!(stem.as_str(), "__init__" | "index") {
                    continue;
                }
                found.push(ModulePage {
                    folder: folder.clone(),
                    // Its file's name, extension included: a Feature of the same name keeps its own.
                    id: format!(
                        "{place}/{}",
                        ids.unique(&slug(path.file_name().unwrap_or(&stem)))
                    ),
                    intro: kanon_imports::module_doc_comment(self.project, path),
                    // Its file's name: what the page documents, as the reader finds it on disk.
                    title: path.file_name().unwrap_or(module.path.as_str()).to_owned(),
                    module,
                });
            }
        }
        self.modules = found;
    }

    fn find_features(&mut self) {
        let mut features = Vec::new();
        for area in &self.areas {
            let folder = area.id.trim_end_matches("/index").to_owned();
            let mut ids = Ids::default();
            // A Feature's page sits beside its folder's sub-folders: they keep their names.
            for other in &self.areas {
                if let Some(name) = other.id.strip_prefix(&format!("{folder}/")) {
                    ids.unique(name.trim_end_matches("/index"));
                }
            }
            for uri in &area.features {
                let Some(document) = self.run.messages.document(uri) else {
                    continue;
                };
                let Some(feature) = &document.feature else {
                    continue;
                };
                let stem = Utf8Path::new(uri).file_stem().unwrap_or("feature");
                features.push(FeatureInfo {
                    uri: uri.clone(),
                    id: format!("{folder}/{}", ids.unique(&slug(stem))),
                    title: feature.name.clone(),
                    folder: area.folder.clone(),
                    anchors: scenario_anchors(document),
                    document,
                });
            }
        }
        self.features = features;
    }

    /// "By tag" sits in Entry points, or in Internals when there is no entry point.
    fn by_tag_id(&self) -> String {
        let section = if self.areas.iter().any(|area| area.entry.is_some()) {
            ENTRY_POINTS
        } else {
            INTERNALS
        };
        format!("{section}/by-tag")
    }

    fn area_of(&self, folder: &Utf8Path) -> Option<&Area<'a>> {
        self.areas.iter().find(|area| area.folder == folder)
    }

    /// A link to a folder's page in Entry points or Internals, or its path.
    fn area_link(&self, folder: &Utf8Path) -> Vec<Inline> {
        match self.area_of(folder) {
            Some(area) => link(&area.title, Target::page(&area.id, None)),
            // The package folder that holds the entry points opens Internals.
            None if self
                .flattened
                .as_ref()
                .is_some_and(|flattened| flattened.folder == folder) =>
            {
                link(
                    "Internals",
                    Target::page(format!("{INTERNALS}/index"), None),
                )
            }
            None => vec![Inline::code(format!("{folder}/"))],
        }
    }

    /// Tags as shown: a decision tag as a link to its record, any other tag as written.
    fn tag_items(&self, tags: &[kanon_gherkin::Tag]) -> Vec<Vec<Inline>> {
        tags.iter()
            .map(|tag| {
                match tag
                    .name
                    .strip_prefix("@adr-")
                    .and_then(|digits| digits.parse::<u32>().ok())
                {
                    Some(number) => self.record_link(number),
                    None => vec![Inline::code(&tag.name)],
                }
            })
            .collect()
    }

    /// A link to a file of the project in its repository, at the commit checked out.
    fn source_url(&self, path: &str, line: Option<u32>) -> Option<String> {
        let file = self.project.root.join(path);
        let (worktree, git) = git_folder(file.parent()?)?;
        let relative = file.strip_prefix(&worktree).ok()?;
        let repository = remote_url(&git)?;
        let commit = head_commit(&git)?;
        let anchor = line.map_or_else(String::new, |line| format!("#L{line}"));
        Some(format!("{repository}/blob/{commit}/{relative}{anchor}"))
    }

    /// A file and line shown as code, linked to the repository when it can be.
    fn source_inline(&self, text: impl Into<String>, path: &str, line: Option<u32>) -> Inline {
        let code = Inline::code(text);
        match self.source_url(path, line) {
            Some(url) => Inline::link(vec![code], Target::Url { url }),
            None => code,
        }
    }

    fn record_link(&self, number: u32) -> Vec<Inline> {
        match self.records.iter().find(|record| record.number == number) {
            Some(record) => link(
                record_heading(record),
                Target::page(record_id(record), None),
            ),
            None => vec![Inline::text(format!("ADR-{number:04}"))],
        }
    }

    /// The link to an entry point's interface, such as an `OpenAPI` page; a command's output is
    /// shown in its own section.
    fn interface_docs(entry: &EntryPoint) -> Option<Vec<Inline>> {
        let docs = entry.interface_docs.as_ref().filter(|docs| is_link(docs))?;
        Some(vec![
            Inline::text("interface "),
            Inline::link(vec![Inline::text(docs)], Target::Url { url: docs.clone() }),
        ])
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

    /// The project's name, as its README's title gives it.
    fn project_name(&self) -> String {
        fs::read_to_string(self.project.root.join("README.md"))
            .ok()
            .and_then(|text| split_title(&text).0)
            .unwrap_or_else(|| "the system".into())
    }

    fn home(&self) -> Result<Page, PagesError> {
        let path = Utf8Path::new("README.md");
        let text = if self.project.root.join(path).is_file() {
            read(self.project, path)?
        } else {
            String::new()
        };
        Ok(Page {
            id: "index".into(),
            title: split_title(&text).0.unwrap_or_else(|| "Home".into()),
            kind: PageKind::Home,
            source_url: None,
            source: self
                .project
                .root
                .join(path)
                .is_file()
                .then(|| path.to_string()),
            blocks: vec![markdown(&text)],
        })
    }

    fn document(&self, path: &Utf8Path) -> Result<Page, PagesError> {
        let text = read(self.project, path)?;
        Ok(Page {
            id: document_id(path),
            title: split_title(&text)
                .0
                .unwrap_or_else(|| path.file_stem().unwrap_or(path.as_str()).to_owned()),
            kind: PageKind::Document,
            source_url: None,
            source: Some(path.to_string()),
            blocks: vec![markdown(text)],
        })
    }

    fn entry_points(&self) -> Page {
        let name = self.project_name();
        let mut blocks = vec![Block::Paragraph {
            text: vec![Inline::text(format!(
                "The parts of {name} that people and other programs use. Their scenarios use {name} from outside, as its users do."
            ))],
        }];
        let entries: Vec<&Area<'a>> = self
            .areas
            .iter()
            .filter(|area| area.entry.is_some())
            .collect();
        blocks.push(Self::area_entries(&entries));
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
            id: format!("{ENTRY_POINTS}/index"),
            title: "Entry points".into(),
            kind: PageKind::EntryPoints,
            source_url: None,
            source: None,
            blocks,
        }
    }

    fn internals(&self) -> Page {
        let mut blocks = Vec::new();
        // The folder it opens with, as every folder's page shows its path.
        if let Some(path) = self
            .flattened
            .as_ref()
            .and_then(|flattened| shown_path(&flattened.folder))
        {
            blocks.push(meta(vec![vec![Inline::code(path)]]));
        }
        if let Some(flattened) = self
            .flattened
            .as_ref()
            .filter(|area| !area.intro.is_empty())
        {
            blocks.push(markdown(&flattened.intro));
        }
        blocks.push(Self::area_entries(&self.children_of(None)));
        if let Some(flattened) = &self.flattened {
            let modules = self.module_entries(&flattened.folder);
            if !modules.is_empty() {
                blocks.push(section("modules", "Modules"));
                blocks.push(Block::Entries { items: modules });
            }
        }
        // The package folder's own module re-exports what its folders define: they document it.
        Page {
            id: format!("{INTERNALS}/index"),
            title: "Internals".into(),
            kind: PageKind::Internals,
            source_url: None,
            source: self
                .flattened
                .as_ref()
                .and_then(|area| area.readme.as_ref().map(ToString::to_string)),
            blocks,
        }
    }

    /// A folder's page: its path and the folders it uses, its README, an entry point's
    /// interface, its Features, its code.
    fn area_page(&self, area: &Area<'a>) -> Result<Page, PagesError> {
        let mut items = Vec::new();
        if self.is_file(&area.folder) {
            items.push(vec![Inline::code(area.folder.as_str())]);
        } else if let Some(path) = shown_path(&area.folder) {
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
        // An interface described by a command, such as `--help`, is what the command prints
        // today (ADR-0018).
        if let Some(command) = area
            .entry
            .and_then(|entry| entry.interface_docs.as_deref())
            .filter(|docs| !is_link(docs))
        {
            let output = interface_output(&self.project.root, command)?;
            blocks.push(section("interface", "Interface"));
            blocks.push(Block::Code {
                code: SourceCode {
                    language: "console".into(),
                    code: format!("$ {command}\n{output}"),
                    source: None,
                    links: Vec::new(),
                    defines: Vec::new(),
                },
            });
        }
        let features = self.features_of(&area.folder);
        if !features.is_empty() {
            blocks.push(section("features", "Features"));
            blocks.push(Self::feature_entries(&features));
        }
        let modules = self.module_entries(&area.folder);
        if !modules.is_empty() {
            blocks.push(section("modules", "Modules"));
            blocks.push(Block::Entries { items: modules });
        }
        if let Some(folder) = self.folders.get(&area.folder) {
            self.api_section(&mut blocks, folder);
        }
        Ok(Page {
            id: area.id.clone(),
            title: area.title.clone(),
            kind: if area.entry.is_some() {
                PageKind::EntryPoint
            } else {
                PageKind::Area
            },
            source_url: None,
            source: area.readme.as_ref().map(ToString::to_string),
            blocks,
        })
    }

    fn pickles_of_document(&self, document: &GherkinDocument) -> Vec<&'a Pickle> {
        self.run
            .messages
            .pickles
            .iter()
            .filter(|pickle| Some(pickle.uri.as_str()) == document.uri.as_deref())
            .collect()
    }

    /// The step definitions the steps of a Feature's scenarios ran, in order of first use.
    fn definitions_of(&self, feature: &FeatureInfo<'a>) -> Vec<&'a StepDefinition> {
        let mut out: Vec<&'a StepDefinition> = Vec::new();
        for pickle in self.pickles_of_document(feature.document) {
            for pickle_step in &pickle.steps {
                let Some(definition) = self.definition_of(Some(pickle_step)) else {
                    continue;
                };
                if !out.iter().any(|known| known.id == definition.id) {
                    out.push(definition);
                }
            }
        }
        out
    }

    fn definition_of(&self, pickle_step: Option<&PickleStep>) -> Option<&'a StepDefinition> {
        let test_step = self.test_steps.get(pickle_step?.id.as_str())?;
        let id = test_step.step_definition_ids.as_ref()?.first()?;
        self.step_definitions.get(id.as_str()).copied()
    }

    /// The fixture a name means for a folder's scenarios: the one its tests folder defines, or
    /// the one the run knows by that name.
    /// The fixture a Feature's steps get for a name, as pytest finds it: the definition in the
    /// folder nearest the Feature's file.
    fn fixture(&self, name: &str, feature: &str) -> Option<&'a FixtureInfo> {
        let place = Utf8Path::new(feature).parent().unwrap_or(Utf8Path::new(""));
        let named = || {
            self.run
                .fixtures
                .iter()
                .filter(move |fixture| fixture.name == name)
        };
        named()
            .filter_map(|fixture| {
                let parent = Utf8Path::new(fixture.path.as_deref()?).parent()?;
                place
                    .starts_with(parent)
                    .then_some((parent.components().count(), fixture))
            })
            .max_by_key(|(depth, _)| *depth)
            .map(|(_, fixture)| fixture)
            .or_else(|| named().next())
    }

    /// The support code a folder's scenarios can use: what its tests folder declares besides
    /// step definitions and fixtures, and what the files of `others` declare.
    fn support_of(&self, folder: &Utf8Path, others: &[String]) -> Vec<kanon_imports::Declared> {
        let mut files: Vec<String> = self
            .folders
            .get(folder)
            .map_or_default(|folder| folder.test_code.iter().map(ToString::to_string).collect());
        for other in others {
            if !files.contains(other) {
                files.push(other.clone());
            }
        }
        let mut out: Vec<kanon_imports::Declared> = Vec::new();
        for file in files {
            for declared in kanon_imports::support_code(&self.project.root, &file) {
                if !out.iter().any(|known| known.name == declared.name) {
                    out.push(declared);
                }
            }
        }
        out
    }

    /// Where Kanon documents its own names, for a step definition's language.
    fn concept_links(language: &str, code: &str) -> Vec<CodeLink> {
        // `target_fixture` is an argument of the keyword the step definition is decorated with.
        let keyword = ["given", "when", "then"]
            .into_iter()
            .find(|keyword| code.contains(&format!("@{keyword}(")))
            .unwrap_or("given");
        let target_fixture = format!("kanon.steps.{keyword}");
        let (site, names): (&str, &[(&str, &str)]) = if language == "python" {
            (
                KANON_PY_STEPS,
                &[
                    ("@given", "kanon.steps.given"),
                    ("@when", "kanon.steps.when"),
                    ("@then", "kanon.steps.then"),
                    ("target_fixture", &target_fixture),
                ],
            )
        } else {
            (
                KANON_TS_STEPS,
                &[
                    ("Given", "code-Given"),
                    ("When", "code-When"),
                    ("Then", "code-Then"),
                ],
            )
        };
        names
            .iter()
            .filter(|(name, _)| mentions(code, name.trim_start_matches('@')))
            .map(|(name, anchor)| CodeLink {
                name: (*name).to_owned(),
                kind: CodeLinkKind::Concept,
                signature_only: true,
                target: Target::Url {
                    url: format!("{site}#{anchor}"),
                },
            })
            .collect()
    }

    /// Links from the names of a function's first line: fixtures, and support code.
    fn name_links(
        &self,
        names: &[String],
        feature: &str,
        support: &[kanon_imports::Declared],
        code: &str,
    ) -> Vec<CodeLink> {
        let mut links = Vec::new();
        for name in names {
            let Some(fixture) = self.fixture(name, feature) else {
                continue;
            };
            let target = match (&fixture.library, &fixture.library_docs) {
                (Some(_), Some(url)) => Target::Url { url: url.clone() },
                (Some(_), None) => continue,
                (None, _) => Target::Anchor {
                    anchor: fixture_anchor(name),
                },
            };
            links.push(CodeLink {
                name: name.clone(),
                kind: CodeLinkKind::Fixture,
                signature_only: true,
                target,
            });
        }
        let first = code.split('\n').take(3).collect::<Vec<_>>().join("\n");
        for declared in support {
            if mentions(&first, &declared.name) {
                links.push(CodeLink {
                    name: declared.name.clone(),
                    kind: CodeLinkKind::Support,
                    signature_only: true,
                    target: Target::Anchor {
                        anchor: support_anchor(&declared.name),
                    },
                });
            }
        }
        links
    }

    /// A Feature's page: its file and decisions, its rule, its scenarios, then the fixtures and
    /// the support code its steps use.
    fn feature_page(&self, info: &FeatureInfo<'a>) -> Page {
        let feature = info
            .document
            .feature
            .as_ref()
            .expect("features have a Feature");
        let mut items = vec![vec![self.source_inline(&info.uri, &info.uri, None)]];
        items.extend(self.tag_items(&feature.tags));
        let mut blocks = vec![meta(items)];
        let description = feature.description.trim();
        if !description.is_empty() {
            blocks.push(markdown(dedent(description)));
        }
        // Support code is what the files of its step definitions and fixtures declare.
        let files: Vec<String> = self
            .definitions_of(info)
            .iter()
            .filter_map(|definition| definition.source_reference.uri.clone())
            .chain(
                self.fixtures_of(info)
                    .iter()
                    .filter_map(|fixture| fixture.path.as_ref().map(ToString::to_string)),
            )
            .collect();
        let support = self.support_of(&info.folder, &files);
        self.feature_children(&mut blocks, feature, info, &support);
        self.test_code(&mut blocks, info, &support);
        Page {
            id: info.id.clone(),
            title: info.title.clone(),
            kind: PageKind::Feature,
            source_url: None,
            source: Some(info.uri.clone()),
            blocks,
        }
    }

    fn feature_children(
        &self,
        blocks: &mut Vec<Block>,
        feature: &Feature,
        info: &FeatureInfo<'a>,
        support: &[kanon_imports::Declared],
    ) {
        let mut background: Vec<Earlier> = Vec::new();
        for child in &feature.children {
            if let Some(it) = &child.background {
                background =
                    self.background(blocks, &it.keyword, &it.steps, "background", info, support);
            }
            if let Some(scenario) = &child.scenario {
                let earlier = background
                    .iter()
                    .map(|step| Earlier {
                        defines: step.defines.clone(),
                        id: step.id.clone(),
                    })
                    .collect();
                self.scenario(blocks, scenario, 2, info, support, earlier);
            }
            if let Some(rule) = &child.rule {
                let anchor = info.anchors[&rule.id].clone();
                blocks.push(heading(
                    2,
                    anchor.clone(),
                    vec![Inline::text(format!("{}: {}", rule.keyword, rule.name))],
                    true,
                ));
                let description = rule.description.trim();
                if !description.is_empty() {
                    blocks.push(markdown(dedent(description)));
                }
                let mut rule_background: Vec<Earlier> = background
                    .iter()
                    .map(|step| Earlier {
                        defines: step.defines.clone(),
                        id: step.id.clone(),
                    })
                    .collect();
                for rule_child in &rule.children {
                    if let Some(it) = &rule_child.background {
                        let own = self.background(
                            blocks,
                            &it.keyword,
                            &it.steps,
                            &format!("{anchor}-background"),
                            info,
                            support,
                        );
                        rule_background.extend(own);
                    }
                    if let Some(scenario) = &rule_child.scenario {
                        let earlier = rule_background
                            .iter()
                            .map(|step| Earlier {
                                defines: step.defines.clone(),
                                id: step.id.clone(),
                            })
                            .collect();
                        self.scenario(blocks, scenario, 3, info, support, earlier);
                    }
                }
            }
        }
    }

    fn background(
        &self,
        blocks: &mut Vec<Block>,
        keyword: &str,
        steps: &[Step],
        prefix: &str,
        info: &FeatureInfo<'a>,
        support: &[kanon_imports::Declared],
    ) -> Vec<Earlier> {
        blocks.push(Block::Label {
            text: keyword.to_owned(),
        });
        let mut trail = Trail::new(prefix, Vec::new());
        let lines = steps
            .iter()
            .map(|step| {
                let pickle_step = self
                    .run
                    .messages
                    .pickles
                    .iter()
                    .filter(|pickle| Some(pickle.uri.as_str()) == info.document.uri.as_deref())
                    .flat_map(|pickle| &pickle.steps)
                    .find(|candidate| candidate.ast_node_ids.first() == Some(&step.id));
                self.step_line(step, pickle_step, false, &mut trail, info, support)
            })
            .collect();
        blocks.push(Block::Steps { steps: lines });
        trail.earlier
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
        support: &[kanon_imports::Declared],
        earlier: Vec<Earlier>,
    ) {
        let anchor = info.anchors[&scenario.id].clone();
        blocks.push(heading(
            level,
            anchor.clone(),
            scenario_title(scenario),
            true,
        ));
        // A scenario's own tags, under its heading: its decisions, then the project's tags.
        if !scenario.tags.is_empty() {
            blocks.push(meta(self.tag_items(&scenario.tags)));
        }
        let description = scenario.description.trim();
        if !description.is_empty() {
            blocks.push(markdown(dedent(description)));
        }
        let mut trail = Trail::new(anchor, earlier);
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
                        let step = own_step(pickle_step)?;
                        Some(self.step_line(
                            step,
                            Some(pickle_step),
                            false,
                            &mut trail,
                            info,
                            support,
                        ))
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
                self.step_line(step, pickle_step, true, &mut trail, info, support)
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

    /// One step: its keyword, its text with the matched values, and the step definition that
    /// ran it, whose first line leads to the fixtures and support code it uses, and to the
    /// earlier step whose value it receives.
    fn step_line(
        &self,
        step: &Step,
        pickle_step: Option<&PickleStep>,
        outline: bool,
        trail: &mut Trail,
        info: &FeatureInfo<'a>,
        support: &[kanon_imports::Declared],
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
        let id = trail.next_id();
        let detail = self
            .definition_of(pickle_step)
            .and_then(|definition| self.step_detail(definition, trail, &id, info, support));
        StepLine {
            keyword: step.keyword.trim().to_owned(),
            text,
            argument,
            id: Some(id),
            detail,
        }
    }

    fn step_detail(
        &self,
        definition: &StepDefinition,
        trail: &mut Trail,
        id: &str,
        info: &FeatureInfo<'a>,
        support: &[kanon_imports::Declared],
    ) -> Option<StepDetail> {
        let uri = definition.source_reference.uri.as_deref()?;
        let line = definition.source_reference.location?.line;
        let source = kanon_imports::definition_source(&self.project.root, uri, line)?;
        let info_of = self.step_infos.get(definition.id.as_str());
        let fixtures: Vec<String> = info_of.map_or_default(|step| step.fixtures.clone());
        let mut links = self.name_links(&fixtures, &info.uri, support, &source.code);
        // A value an earlier step of the scenario returned leads to that step.
        for name in &fixtures {
            if let Some(setter) = trail
                .earlier
                .iter()
                .rev()
                .find(|earlier| earlier.defines.contains(name))
            {
                links.retain(|known| known.name != *name);
                links.push(CodeLink {
                    name: name.clone(),
                    kind: CodeLinkKind::Fixture,
                    signature_only: true,
                    target: Target::Anchor {
                        anchor: setter.id.clone(),
                    },
                });
            }
        }
        links.extend(Self::concept_links(
            source.language,
            first_line(&source.code),
        ));
        let defines = defined_fixtures(&source.code);
        trail.earlier.push(Earlier {
            defines: defines.clone(),
            id: id.to_owned(),
        });
        Some(StepDetail {
            doc: info_of.and_then(|step| step.doc.clone()),
            code: SourceCode {
                language: source.language.into(),
                code: source.code,
                source: Some(format!("{uri}:{line}")),
                links,
                defines,
            },
        })
    }

    /// The project's fixtures a Feature's steps use, and those they are built from.
    fn fixtures_of(&self, info: &FeatureInfo<'a>) -> Vec<&'a FixtureInfo> {
        let mut fixtures: Vec<&'a FixtureInfo> = Vec::new();
        let mut pending: Vec<String> = self
            .definitions_of(info)
            .iter()
            .filter_map(|definition| self.step_infos.get(definition.id.as_str()))
            .flat_map(|step| step.fixtures.clone())
            .collect();
        while !pending.is_empty() {
            let name = pending.remove(0);
            let Some(fixture) = self.fixture(&name, &info.uri) else {
                continue;
            };
            if fixture.library.is_some() || fixtures.iter().any(|known| known.name == fixture.name)
            {
                continue;
            }
            fixtures.push(fixture);
            pending.extend(fixture.uses.iter().cloned());
        }
        fixtures
    }

    /// The end of a Feature's page: the fixtures its steps use, and what they are built from,
    /// then the support code its steps and fixtures call.
    fn test_code(
        &self,
        blocks: &mut Vec<Block>,
        info: &FeatureInfo<'a>,
        support: &[kanon_imports::Declared],
    ) {
        let fixtures = self.fixtures_of(info);
        let mut codes: Vec<String> = self
            .definitions_of(info)
            .iter()
            .filter_map(|definition| {
                let uri = definition.source_reference.uri.as_deref()?;
                let line = definition.source_reference.location?.line;
                kanon_imports::definition_source(&self.project.root, uri, line)
                    .map(|source| source.code)
            })
            .collect();
        let mut fixture_blocks = Vec::new();
        for fixture in &fixtures {
            let (Some(path), Some(line)) = (&fixture.path, fixture.line) else {
                continue;
            };
            let Some(source) =
                kanon_imports::definition_source(&self.project.root, path.as_str(), line)
            else {
                continue;
            };
            let kind = kanon_imports::fixture_types(&self.project.root, path.as_str())
                .into_iter()
                .find(|(name, _)| *name == fixture.name)
                .map(|(_, kind)| kind);
            let mut title = vec![Inline::code(&fixture.name)];
            if let Some(kind) = &kind {
                title.push(Inline::text(": "));
                title.push(
                    match support.iter().find(|declared| declared.name == *kind) {
                        Some(declared) => Inline::link(
                            vec![Inline::code(kind)],
                            Target::Anchor {
                                anchor: support_anchor(&declared.name),
                            },
                        ),
                        None => Inline::code(kind),
                    },
                );
                codes.push(kind.clone());
            }
            fixture_blocks.push(heading(3, fixture_anchor(&fixture.name), title, true));
            if let Some(doc) = &fixture.doc {
                fixture_blocks.push(markdown(doc));
            }
            let links = self.name_links(&fixture.uses, &info.uri, support, &source.code);
            codes.push(source.code.clone());
            fixture_blocks.push(Block::Code {
                code: SourceCode {
                    language: source.language.into(),
                    code: source.code,
                    source: Some(format!("{path}:{line}")),
                    links,
                    defines: Vec::new(),
                },
            });
        }
        if !fixture_blocks.is_empty() {
            blocks.push(section("fixtures", "Fixtures"));
            blocks.extend(fixture_blocks);
        }
        Self::support_section(blocks, support, &codes);
    }

    /// The support code the shown code mentions, and the support code that one mentions in turn.
    fn support_section(
        blocks: &mut Vec<Block>,
        support: &[kanon_imports::Declared],
        codes: &[String],
    ) {
        // What the page's code uses, and what that uses in turn; a class shows only the
        // methods called, as each step definition and fixture is shown on the page using it.
        let mut shown: Vec<(&kanon_imports::Declared, String)> = Vec::new();
        loop {
            let all: Vec<&str> = codes
                .iter()
                .map(String::as_str)
                .chain(shown.iter().map(|(_, code)| code.as_str()))
                .collect();
            let next: Vec<(&kanon_imports::Declared, String)> = support
                .iter()
                .filter(|declared| {
                    shown.iter().any(|(other, _)| other.name == declared.name)
                        || all.iter().any(|code| mentions(code, &declared.name))
                })
                .map(|declared| {
                    // What else the page shows calls it; its own code does not.
                    let others: Vec<&str> = codes
                        .iter()
                        .map(String::as_str)
                        .chain(
                            shown
                                .iter()
                                .filter(|(other, _)| other.name != declared.name)
                                .map(|(_, code)| code.as_str()),
                        )
                        .collect();
                    (declared, used_methods(declared, &others))
                })
                .collect();
            let same = next.len() == shown.len()
                && next
                    .iter()
                    .zip(&shown)
                    .all(|((a, x), (b, y))| a.name == b.name && x == y);
            shown = next;
            if same {
                break;
            }
        }
        if shown.is_empty() {
            return;
        }
        blocks.push(section("support-code", "Support code"));
        for (declared, code) in shown {
            blocks.push(heading(
                3,
                support_anchor(&declared.name),
                vec![Inline::code(&declared.name)],
                true,
            ));
            if let Some(doc) = &declared.doc {
                blocks.push(markdown(doc));
            }
            let others: Vec<CodeLink> = support
                .iter()
                .filter(|other| {
                    other.name != declared.name && mentions(first_line(&declared.code), &other.name)
                })
                .map(|other| CodeLink {
                    name: other.name.clone(),
                    kind: CodeLinkKind::Support,
                    signature_only: true,
                    target: Target::Anchor {
                        anchor: support_anchor(&other.name),
                    },
                })
                .collect();
            blocks.push(Block::Code {
                code: SourceCode {
                    language: declared.language.into(),
                    code,
                    source: Some(format!("{}:{}", declared.path, declared.line)),
                    links: others,
                    defines: Vec::new(),
                },
            });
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
        Page {
            id: self.by_tag_id(),
            title: "By tag".into(),
            kind: PageKind::ByTag,
            source_url: None,
            source: None,
            blocks,
        }
    }

    /// A folder's modules, for the language's documentation tool: a Python module by its name,
    /// its package's `__init__` as the package; a TypeScript file by its path.
    fn modules_of(&self, folder: &Folder) -> Vec<ApiModule> {
        let known: BTreeSet<&Utf8Path> = self
            .project
            .files
            .iter()
            .map(|file| file.path.as_path())
            .collect();
        let package = folder
            .code
            .iter()
            .any(|path| path.file_name() == Some("__init__.py"));
        let mut modules = Vec::new();
        for path in &folder.code {
            match Language::from_extension(path.extension().unwrap_or("")) {
                Some(Language::Python) => {
                    let Some(stem) = path.file_stem() else {
                        continue;
                    };
                    // `__main__` and other dunder files are how Python runs a package, not
                    // modules of it.
                    let mut parts = Vec::new();
                    if stem != "__init__" {
                        if stem.starts_with("__") {
                            continue;
                        }
                        parts.push(stem);
                    }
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
                    if parts.is_empty() {
                        continue;
                    }
                    parts.reverse();
                    modules.push(ApiModule {
                        language: "python".into(),
                        name: parts.join("."),
                        path: path.to_string(),
                    });
                }
                // In a Python package, a script is an asset it ships, such as a plugin's.
                Some(Language::TypeScript) if !path.as_str().ends_with(".d.ts") && !package => {
                    modules.push(ApiModule {
                        language: "typescript".into(),
                        name: path.to_string(),
                        path: path.to_string(),
                    });
                }
                _ => {}
            }
        }
        modules
    }

    /// A folder's Code section: its modules, or only its package's own module when its other
    /// modules have pages of their own.
    fn api_section(&self, blocks: &mut Vec<Block>, folder: &Folder) {
        let paged: BTreeSet<&str> = self
            .modules
            .iter()
            .map(|module| module.module.path.as_str())
            .collect();
        let modules: Vec<ApiModule> = self
            .modules_of(folder)
            .into_iter()
            .filter(|module| !paged.contains(module.path.as_str()))
            .collect();
        if modules.is_empty() {
            return;
        }
        blocks.push(section("code", "Code"));
        blocks.push(Block::Api { modules });
    }

    /// The pages of a folder's modules, listed on the folder's page.
    fn module_entries(&self, folder: &Utf8Path) -> Vec<Entry> {
        self.modules
            .iter()
            .filter(|module| module.folder == folder)
            .map(|module| Entry {
                title: vec![Inline::link(
                    vec![Inline::code(&module.title)],
                    Target::page(&module.id, None),
                )],
                summary: module.intro.as_deref().and_then(first_sentence),
            })
            .collect()
    }

    /// A module's page: its file, its doc comment, then its code.
    fn module_page(module: &ModulePage) -> Page {
        let mut blocks = vec![meta(vec![vec![Inline::code(&module.module.path)]])];
        if let Some(intro) = &module.intro {
            blocks.push(markdown(intro));
        }
        blocks.push(section("code", "Code"));
        blocks.push(Block::Api {
            modules: vec![module.module.clone()],
        });
        Page {
            id: module.id.clone(),
            title: module.title.clone(),
            kind: PageKind::Module,
            source_url: None,
            source: Some(module.module.path.clone()),
            blocks,
        }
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
                    Target::page(record_id(record), None),
                ),
                meta: self.status_line(record),
                summary: record.chosen_option.clone(),
                superseded: record.is_superseded(),
            })
            .collect();
        Page {
            id: DECISIONS_INDEX.into(),
            title: "Decisions".into(),
            kind: PageKind::Decisions,
            source_url: None,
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
                    vec![Inline::link(
                        scenario_title(scenario),
                        Target::page(&feature.id, Some(feature.anchors[&scenario.id].clone())),
                    )]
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
            id: record_id(record),
            title: record_heading(record),
            kind: PageKind::Decision,
            source_url: None,
            source: Some(record.path.to_string()),
            blocks,
        }
    }

    /// "Guides": the custom documents, opened by `docs/index.md` when there is one. They keep
    /// the order of `docs.include`: a folder's documents in name order, a file where it is
    /// listed. Below the folder they all share, a document in a folder lands in a sub-section
    /// named after it.
    fn guides(&self, site: &Site) -> Option<NavItem> {
        let mut documents: Vec<&Page> = Vec::new();
        for entry in &self.project.configuration.docs.include {
            let mut found: Vec<&Page> = site
                .pages
                .iter()
                .filter(|page| {
                    page.kind == PageKind::Document
                        && page.id != "guides/index"
                        && page.source.as_deref().is_some_and(|source| {
                            without_extension(source) == without_extension(entry.as_str())
                                || source.starts_with(&format!("{entry}/"))
                        })
                        && !documents.iter().any(|listed| listed.id == page.id)
                })
                .collect();
            found.sort_by(|a, b| a.id.cmp(&b.id));
            documents.extend(found);
        }
        let folder = |page: &Page| -> Utf8PathBuf {
            Utf8Path::new(&page.id)
                .parent()
                .map_or_default(Utf8Path::to_owned)
        };
        let shared = documents.iter().map(|page| folder(page)).reduce(|a, b| {
            a.components()
                .zip(b.components())
                .take_while(|(x, y)| x == y)
                .map(|(x, _)| x)
                .collect()
        });
        let mut guides: Vec<NavItem> = Vec::new();
        for page in documents {
            let item = NavItem::page(&page.title, &page.id);
            let below = shared.as_ref().and_then(|shared| {
                folder(page)
                    .strip_prefix(shared)
                    .ok()
                    .map(Utf8Path::to_owned)
            });
            let Some(name) = below.as_deref().and_then(Utf8Path::file_name) else {
                guides.push(item);
                continue;
            };
            let mut letters = name.chars();
            let label: String = letters
                .next()
                .map_or_default(|first| first.to_uppercase().chain(letters).collect());
            match guides
                .iter_mut()
                .find(|existing| existing.page.is_none() && existing.title == label)
            {
                Some(section) => section.children.push(item),
                None => guides.push(NavItem::section(label, vec![item])),
            }
        }
        let index = site.pages.iter().find(|page| page.id == "guides/index");
        (index.is_some() || !guides.is_empty()).then(|| {
            let mut section = NavItem::section("Guides", guides);
            section.page = index.map(|page| page.id.clone());
            section
        })
    }

    fn nav(&self, site: &Site) -> Vec<NavItem> {
        let mut nav = vec![NavItem::page("Home", "index")];
        nav.extend(self.guides(site));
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
                item.children.extend(self.module_items(&area.folder));
                item
            })
            .collect();
        if !entries.is_empty() {
            let mut item = NavItem::page("Entry points", format!("{ENTRY_POINTS}/index"));
            item.children = entries;
            if self.by_tag {
                item.children
                    .push(NavItem::page("By tag", self.by_tag_id()));
            }
            nav.push(item);
        }
        if self.has_internals() {
            let mut item = NavItem::page("Internals", format!("{INTERNALS}/index"));
            item.children = self.area_tree(None, &features);
            if let Some(flattened) = &self.flattened {
                item.children.extend(self.module_items(&flattened.folder));
            }
            if !self.areas.iter().any(|area| area.entry.is_some()) && self.by_tag {
                item.children
                    .push(NavItem::page("By tag", self.by_tag_id()));
            }
            nav.push(item);
        }
        if !self.records.is_empty() {
            let mut item = NavItem::page("Decisions", DECISIONS_INDEX);
            item.children = self
                .records
                .iter()
                .map(|record| {
                    let mut child = NavItem::page(record_heading(record), record_id(record));
                    child.muted = record.is_superseded();
                    child
                })
                .collect();
            nav.push(item);
        }
        nav.push(NavItem::page("About these docs", "about"));
        nav
    }

    fn module_items(&self, folder: &Utf8Path) -> Vec<NavItem> {
        self.modules
            .iter()
            .filter(|module| module.folder == folder)
            .map(|module| NavItem::page(&module.title, &module.id))
            .collect()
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
                item.children.extend(self.module_items(&area.folder));
                item.children
                    .extend(self.area_tree(Some(&area.folder), features));
                item
            })
            .collect()
    }
}

/// The first line of some code, or its first lines up to the one that opens the body: where a
/// function names what it receives.
fn first_line(code: &str) -> &str {
    let mut end = 0;
    for (index, line) in code.split_inclusive('\n').enumerate() {
        end += line.len();
        let trimmed = line.trim_end();
        if index >= 2 || trimmed.ends_with(':') || trimmed.ends_with('{') {
            break;
        }
    }
    &code[..end.min(code.len())]
}

/// The sections a site has, for its About page.
#[derive(Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
struct Sections {
    entry_points: bool,
    internals: bool,
    /// Whether a folder of Internals has scenarios.
    internal_scenarios: bool,
    decisions: bool,
    /// Whether the pages name the commit they come from.
    commit: bool,
}

/// What this documentation is, how to read it and where each part comes from, for the sections
/// this site has.
fn about_page(sections: Sections) -> Page {
    let mut read = Vec::new();
    if sections.entry_points {
        read.push(
            "- **Entry points**: the parts people or other programs use. Their \
             scenarios use the system from outside, as its users do.",
        );
    }
    if sections.internals {
        read.push(if sections.internal_scenarios {
            "- **Internals**: the rest of the code, what the entry points are built from: its \
             folders, nested as they are, and the modules of a folder that holds several. \
             Their scenarios run one folder's code on its own."
        } else {
            "- **Internals**: the rest of the code, what the entry points are built from: its \
             folders, nested as they are, and the modules of a folder that holds several."
        });
    }
    read.push(
        "- A folder's page opens with its README and the folders it uses, lists its Features, \
         and ends with the documentation of its code: each name's signature, then its \
         definition or its source.",
    );
    read.push(
        "- Each **Feature** states a rule, then shows it with scenarios: examples that ran as \
         tests. In a step, the highlighted values are those its step definition received. Open \
         a step to see its step definition. The end of the page shows the fixtures its \
         scenarios use and the support code they call; in the signature of shown code, their \
         names lead there.",
    );
    if sections.decisions {
        read.push(
            "- **Decisions**: why the system works this way. Each decision lists the scenarios \
             that show it.",
        );
    }
    let generated = if sections.commit {
        "the day it was generated and the commit it comes from"
    } else {
        "the day it was generated"
    };
    let text = format!(
        "This site is generated by [Kanon]({KANON_SITE}) from the project's code, its scenarios, \
         its READMEs and its decision records, after a run in which every scenario passed. It \
         cannot describe behaviour the code does not have. Every page ends with {generated}.

## How to read it

{}

## Where each part comes from

- **Home, guides and folder introductions**: the project's Markdown files, as written.
- **Features and scenarios**: the `.feature` files beside the code, run by the project's test \
runner.
- **Step definitions, fixtures and support code**: the project's test code, as the run used \
it.
- **Code**: the code's doc comments, and its source.
",
        read.join("\n")
    );
    Page {
        id: "about".into(),
        title: "About these docs".into(),
        kind: PageKind::About,
        source_url: None,
        source: None,
        blocks: vec![markdown(text)],
    }
}

/// The page of a hand-written document: its path without `docs/`, so guides sit at `/guides/`.
fn document_id(path: &Utf8Path) -> String {
    let id = without_extension(path.as_str());
    id.strip_prefix("docs/")
        .map_or(id.clone(), ToOwned::to_owned)
}

/// Points the links of hand-written Markdown at the pages their files became, from the page
/// each became: `docs/index.md` at `guides/index`, a decision record at `decisions/…`.
fn relink_documents(site: &mut Site) {
    let pages: HashMap<String, String> = site
        .pages
        .iter()
        .filter_map(|page| {
            let source = page.source.as_deref()?;
            let markdown = Utf8Path::new(source)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"));
            markdown.then(|| (source.to_owned(), page.id.clone()))
        })
        .collect();
    let pattern = Regex::new(r"\]\(([^)#\s]+\.md)(#[^)\s]*)?\)").expect("valid pattern");
    for page in &mut site.pages {
        let base = page
            .source
            .as_deref()
            .and_then(|source| Utf8Path::new(source).parent())
            .map_or_default(Utf8Path::to_owned);
        let here = Utf8Path::new(&page.id)
            .parent()
            .map_or_default(Utf8Path::to_owned);
        for block in &mut page.blocks {
            let Block::Markdown { text } = block else {
                continue;
            };
            *text = pattern
                .replace_all(text, |found: &regex::Captures<'_>| {
                    let target = &found[1];
                    let anchor = found.get(2).map_or("", |anchor| anchor.as_str());
                    if target.contains("://") {
                        return found[0].to_owned();
                    }
                    let resolved = normalize(&base.join(target));
                    match pages.get(resolved.as_str()) {
                        Some(id) => format!("]({}.md{anchor})", relative(&here, Utf8Path::new(id))),
                        None => found[0].to_owned(),
                    }
                })
                .into_owned();
        }
    }
}

/// A path with its `.` and `..` resolved, as text.
fn normalize(path: &Utf8Path) -> Utf8PathBuf {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.as_str().split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    Utf8PathBuf::from(parts.join("/"))
}

/// The relative path from the folder `from` to `to`.
fn relative(from: &Utf8Path, to: &Utf8Path) -> String {
    let from: Vec<&str> = from
        .as_str()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let to: Vec<&str> = to
        .as_str()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - shared];
    parts.extend(&to[shared..]);
    parts.join("/")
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

/// The Git repository holding `start`: its working tree, and its Git folder. A submodule or a
/// worktree has a `.git` file that points at its Git folder.
fn git_folder(start: &Utf8Path) -> Option<(Utf8PathBuf, Utf8PathBuf)> {
    let worktree = start
        .ancestors()
        .find(|folder| folder.join(".git").exists())?;
    let mut git = worktree.join(".git");
    if git.is_file() {
        let pointer = fs::read_to_string(&git).ok()?;
        let target = pointer.trim().strip_prefix("gitdir:")?.trim();
        git = worktree.join(target);
    }
    Some((worktree.to_owned(), git))
}

/// The commit checked out, in full.
fn head_commit(git: &Utf8Path) -> Option<String> {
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
    (hash.len() >= 7 && hash.chars().all(|char| char.is_ascii_hexdigit())).then_some(hash)
}

/// The web address of the `origin` remote, such as `https://github.com/owner/repository`.
fn remote_url(git: &Utf8Path) -> Option<String> {
    let config = fs::read_to_string(git.join("config")).ok()?;
    let mut in_origin = false;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_origin = line == "[remote \"origin\"]";
            continue;
        }
        let Some(url) = line.strip_prefix("url").map(str::trim) else {
            continue;
        };
        let Some(url) = url.strip_prefix('=').map(str::trim) else {
            continue;
        };
        if !in_origin {
            continue;
        }
        let url = url.strip_suffix(".git").unwrap_or(url);
        // git@host:owner/repository is https://host/owner/repository on the web.
        if let Some(rest) = url.strip_prefix("git@") {
            let (host, path) = rest.split_once(':')?;
            return Some(format!("https://{host}/{path}"));
        }
        return url.starts_with("https://").then(|| url.to_owned());
    }
    None
}

/// The commit checked out in the Git repository holding `root`, shortened as Git shows it, and
/// its web address.
fn commit(root: &Utf8Path) -> (Option<String>, Option<String>) {
    let Some((_, git)) = git_folder(root) else {
        return (None, None);
    };
    let Some(hash) = head_commit(&git) else {
        return (None, None);
    };
    let url = remote_url(&git).map(|repository| format!("{repository}/commit/{hash}"));
    (Some(hash[..7].to_owned()), url)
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
    fn a_class_shows_the_methods_called() {
        let root = std::env::temp_dir().join("kanon-used-methods");
        let root = Utf8Path::from_path(&root).unwrap();
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(
            root.join("conftest.py"),
            "class Shelf:\n    \"\"\"Keeps books.\"\"\"\n\n    def __init__(self) -> None:\n        self.books = []\n\n    def add(self, title: str) -> None:\n        self.books.append(self.clean(title))\n\n    def clean(self, title: str) -> str:\n        return title.strip()\n\n    # Reading the shelf.\n    def count(self) -> int:\n        return len(self.books)\n",
        )
        .unwrap();
        let shelf = &kanon_imports::support_code(root, "conftest.py")[0];
        // Only constructed: the code under test may call any of its methods.
        assert_eq!(used_methods(shelf, &["Shelf()"]), shelf.code);
        // Handed to other code, which may call any of its methods, whatever else is called.
        assert_eq!(
            used_methods(
                shelf,
                &["Library(shelf=Shelf(), name=\"x\")", "shelf.add(title)"]
            ),
            shelf.code
        );
        assert_eq!(
            used_methods(shelf, &["new Library({ shelf: new Shelf() })"]),
            shelf.code
        );
        assert_eq!(
            used_methods(shelf, &["shelf.add(title)"]),
            "class Shelf:\n    def __init__(self) -> None:\n        self.books = []\n\n    def add(self, title: str) -> None:\n        self.books.append(self.clean(title))\n\n    def clean(self, title: str) -> str:\n        return title.strip()\n\n    # …"
        );
    }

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
