//! The `kanon` command: `kanon check` and `kanon baseline`.
//!
//! Gherkin is parsed by Cucumber's official parser in the Python or Node package, so the
//! command runs in two steps: [`feature_files`] lists what to parse, then [`run`] takes the
//! resulting Cucumber Messages.

use std::fmt::Write as _;

use camino::{Utf8Path, Utf8PathBuf};
use clap::{Parser, Subcommand};
use kanon_configuration::{DECISIONS_FOLDER, FileKind, Project};
use kanon_diagnostics::{BASELINE_FILE, Baseline, Diagnostic};
use kanon_gherkin::Messages;
use kanon_imports::ImportGraph;
use kanon_pages::{FixtureInfo, Run, StepInfo};
use serde::Deserialize;

#[derive(Parser)]
#[command(
    name = "kanon",
    version,
    about = "Documentation that can't drift from the code."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run every check and list the violations not recorded in the baseline.
    Check,
    /// Record today's violations in .kanon-baseline.json. An existing baseline only shrinks.
    Baseline,
}

/// What a command printed, and the exit code it ends with.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn error(message: impl std::fmt::Display) -> Self {
        Self {
            code: 2,
            stdout: String::new(),
            stderr: format!("kanon: {message}\n"),
        }
    }
}

/// The project root, and every `.feature` file in it, relative to the root. The caller parses
/// them with Cucumber's official parser, with each file's relative path as its `uri`.
pub fn feature_files(cwd: &Utf8Path) -> Result<(Utf8PathBuf, Vec<Utf8PathBuf>), String> {
    let project = Project::discover(cwd).map_err(|error| error.to_string())?;
    let files = project
        .files
        .iter()
        .filter(|file| file.kind == FileKind::Feature)
        .map(|file| file.path.clone())
        .collect();
    Ok((project.root, files))
}

/// Runs the command line `argv` (without the program name) from `cwd`, with the scenarios
/// parsed into `messages` (newline-delimited Cucumber Messages).
#[must_use]
pub fn run(argv: &[String], cwd: &Utf8Path, messages: &str, extra: Vec<Diagnostic>) -> Outcome {
    let arguments = std::iter::once("kanon".to_owned()).chain(argv.iter().cloned());
    let cli = match Cli::try_parse_from(arguments) {
        Ok(cli) => cli,
        Err(error) => {
            let text = error.render().to_string();
            return if error.use_stderr() {
                Outcome {
                    code: 2,
                    stdout: String::new(),
                    stderr: text,
                }
            } else {
                Outcome {
                    code: 0,
                    stdout: text,
                    stderr: String::new(),
                }
            };
        }
    };
    let project = match Project::discover(cwd) {
        Ok(project) => project,
        Err(error) => return Outcome::error(error),
    };
    let messages = match Messages::from_ndjson(messages) {
        Ok(messages) => messages,
        Err(error) => {
            return Outcome::error(format!(
                "the parsed scenarios are not valid Cucumber Messages: {error}"
            ));
        }
    };
    let mut diagnostics = check(&project, &messages);
    diagnostics.extend(extra);
    kanon_diagnostics::sort(&mut diagnostics);
    let path = project.root.join(BASELINE_FILE);
    let existing = match Baseline::read(&path) {
        Ok(existing) => existing,
        Err(error) => return Outcome::error(error),
    };
    match cli.command {
        Command::Check => {
            let (new, still_found) = match &existing {
                Some(baseline) => baseline.apply(diagnostics),
                None => (diagnostics, Baseline::default()),
            };
            if let Some(baseline) = &existing
                && *baseline != still_found
                && let Err(error) = still_found.write(&path)
            {
                return Outcome::error(error);
            }
            report(&new)
        }
        Command::Baseline => {
            let now = Baseline::from_diagnostics(&diagnostics);
            let baseline = match &existing {
                Some(existing) => now.intersect(existing),
                None => now,
            };
            if let Err(error) = baseline.write(&path) {
                return Outcome::error(error);
            }
            let recorded = diagnostics.len() - baseline.apply(diagnostics.clone()).0.len();
            let noun = if recorded == 1 {
                "violation"
            } else {
                "violations"
            };
            Outcome {
                code: 0,
                stdout: format!("Recorded {recorded} {noun} in {BASELINE_FILE}.\n"),
                stderr: String::new(),
            }
        }
    }
}

fn report(diagnostics: &[Diagnostic]) -> Outcome {
    let mut stdout = String::new();
    for diagnostic in diagnostics {
        let _ = writeln!(stdout, "{diagnostic}");
    }
    if !diagnostics.is_empty() {
        let noun = if diagnostics.len() == 1 {
            "violation"
        } else {
            "violations"
        };
        let _ = writeln!(stdout, "Found {} {noun}.", diagnostics.len());
    }
    Outcome {
        code: i32::from(!diagnostics.is_empty()),
        stdout,
        stderr: String::new(),
    }
}

/// Every rule checked before tests run.
#[must_use]
pub fn check(project: &Project, messages: &Messages) -> Vec<Diagnostic> {
    let mut diagnostics = project.check_layout();
    for error in &messages.parse_errors {
        let path = error.source.uri.clone().unwrap_or_default();
        let mut diagnostic = Diagnostic::new("gherkin-syntax", path, error.message.clone());
        if let Some(location) = error.source.location {
            diagnostic = diagnostic.at_line(location.line);
        }
        diagnostics.push(diagnostic);
    }
    let (graph, syntax_errors) = ImportGraph::build(project);
    diagnostics.extend(syntax_errors);
    diagnostics.extend(kanon_imports::check_step_imports(project, &graph));
    let (records, record_errors) =
        kanon_decisions::read_records(&project.root, Utf8Path::new(DECISIONS_FOLDER));
    diagnostics.extend(record_errors);
    diagnostics.extend(kanon_decisions::check_tags(
        &records,
        &kanon_decisions::tag_uses(messages),
    ));
    diagnostics.extend(kanon_decisions::check_code(project));
    diagnostics.extend(kanon_pages::check_links(project, &records));
    kanon_diagnostics::sort(&mut diagnostics);
    diagnostics
}

/// The project as JSON: its root, configuration and files, each with its folder and level.
/// Wrappers use it instead of reading `kanon.toml` again.
pub fn project_json(cwd: &Utf8Path) -> Result<String, String> {
    let project = Project::discover(cwd).map_err(|error| error.to_string())?;
    Ok(serde_json::to_string(&project).expect("a project always serialises"))
}

/// A finished test run, as a wrapper reports it to [`write_pages`].
#[derive(Deserialize)]
pub struct RunReport {
    /// Newline-delimited Cucumber Messages from the run, parsing included.
    pub messages: String,
    #[serde(default)]
    pub steps: Vec<StepInfo>,
    #[serde(default)]
    pub fixtures: Vec<FixtureInfo>,
}

/// Writes the documentation pages from a run. Fails unless every scenario passed.
pub fn write_pages(cwd: &Utf8Path, report: &str) -> Result<Utf8PathBuf, String> {
    let project = Project::discover(cwd).map_err(|error| error.to_string())?;
    let report: RunReport =
        serde_json::from_str(report).map_err(|error| format!("not a valid run report: {error}"))?;
    let messages = Messages::from_ndjson(&report.messages).map_err(|error| error.to_string())?;
    let run = Run {
        messages,
        steps: report.steps,
        fixtures: report.fixtures,
    };
    let (records, _) =
        kanon_decisions::read_records(&project.root, Utf8Path::new(DECISIONS_FOLDER));
    let (graph, _) = ImportGraph::build(&project);
    let pages =
        kanon_pages::build(&project, &records, &graph, &run).map_err(|error| error.to_string())?;
    kanon_pages::write(&project, &pages).map_err(|error| error.to_string())?;
    Ok(project.root.join(&project.configuration.docs.output))
}
