//! The `kanon` command: `kanon check`, `kanon baseline` and `kanon pages`.
//!
//! Gherkin is parsed by Cucumber's official parser in the Python or Node package, so the
//! command runs in two steps: [`feature_files`] lists what to parse, then [`run`] takes the
//! resulting Cucumber Messages.

use std::fmt::Write as _;

use camino::{Utf8Path, Utf8PathBuf};
use clap::{Parser, Subcommand};
use kanon_configuration::{FileKind, Project};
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
    /// Write the documentation model from the reports of several test runs, such as a pytest
    /// run and a vitest run of the same project. Every run must have passed.
    Pages {
        /// Run reports, as written by the test runners. `NAME=PATH` names the run: its step
        /// definitions and fixtures are then shown under that name, such as `kanon-py=python.json`.
        #[arg(required = true)]
        reports: Vec<String>,
        /// Remove this prefix from the file paths in the reports, for runs made in a project
        /// that holds this one in a subfolder.
        #[arg(long)]
        strip: Option<String>,
    },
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
    if let Command::Pages { reports, strip } = &cli.command {
        return pages_from_reports(&project, cwd, reports, strip.as_deref());
    }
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
        Command::Pages { .. } => unreachable!("handled above"),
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
        kanon_decisions::read_records(&project.root, &project.configuration.decisions);
    diagnostics.extend(record_errors);
    let has_scenarios = messages.documents.iter().any(|document| {
        document
            .feature
            .as_ref()
            .is_some_and(|feature| !feature.children.is_empty())
    });
    diagnostics.extend(kanon_decisions::check_tags(
        &records,
        &kanon_decisions::tag_uses(messages),
        has_scenarios,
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

/// A finished test run, as a wrapper reports it: the Cucumber Messages of the run, parsing
/// included, and what the runner knows of steps and fixtures.
#[derive(Deserialize)]
pub struct RunReport {
    /// Newline-delimited Cucumber Messages from the run, parsing included.
    pub messages: String,
    #[serde(default)]
    pub steps: Vec<StepInfo>,
    #[serde(default)]
    pub fixtures: Vec<FixtureInfo>,
}

fn read_report(text: &str) -> Result<Run, String> {
    let report: RunReport =
        serde_json::from_str(text).map_err(|error| format!("not a valid run report: {error}"))?;
    let messages = Messages::from_ndjson(&report.messages).map_err(|error| error.to_string())?;
    Ok(Run {
        messages,
        steps: report.steps,
        fixtures: report.fixtures,
    })
}

/// Builds the model from one run and writes it.
fn write_model(project: &Project, run: &Run) -> Result<Utf8PathBuf, String> {
    let (records, _) =
        kanon_decisions::read_records(&project.root, &project.configuration.decisions);
    let (graph, _) = ImportGraph::build(project);
    let site =
        kanon_pages::build(project, &records, &graph, run).map_err(|error| error.to_string())?;
    kanon_pages::write(project, &site).map_err(|error| error.to_string())
}

/// Writes the documentation model from a finished run. Fails unless every scenario passed.
pub fn write_pages(cwd: &Utf8Path, report: &str) -> Result<Utf8PathBuf, String> {
    let project = Project::discover(cwd).map_err(|error| error.to_string())?;
    write_model(&project, &read_report(report)?)
}

fn pages_from_reports(
    project: &Project,
    cwd: &Utf8Path,
    reports: &[String],
    strip: Option<&str>,
) -> Outcome {
    let mut runs = Vec::new();
    for report in reports {
        let (label, path) = match report.split_once('=') {
            Some((label, path)) => (Some(label), Utf8Path::new(path)),
            None => (None, Utf8Path::new(report.as_str())),
        };
        let text = match std::fs::read_to_string(cwd.join(path)) {
            Ok(text) => text,
            Err(error) => return Outcome::error(format!("{path}: {error}")),
        };
        match read_report(&text) {
            Ok(mut run) => {
                if let Some(prefix) = strip {
                    strip_prefix(&mut run, prefix);
                }
                if let Some(label) = label {
                    label_run(&mut run, label);
                }
                runs.push(run);
            }
            Err(error) => return Outcome::error(format!("{path}: {error}")),
        }
    }
    let run = match kanon_pages::join(runs) {
        Ok(run) => run,
        Err(error) => return Outcome::error(error),
    };
    match write_model(project, &run) {
        Ok(path) => Outcome {
            code: 0,
            stdout: format!(
                "Wrote {}.\n",
                path.strip_prefix(&project.root).unwrap_or(&path)
            ),
            stderr: String::new(),
        },
        Err(error) => Outcome::error(error),
    }
}

/// Shows a run's step definitions and fixtures under `label`, the project that defines them.
/// Fixtures the project defines are named `label/name`, so two runs' fixtures of the same name
/// stay apart; a library's fixtures, such as pytest's `tmp_path`, keep their own name.
fn label_run(run: &mut Run, label: &str) {
    for definition in &mut run.messages.step_definitions {
        if let Some(uri) = &mut definition.source_reference.uri {
            *uri = format!("{label}/{uri}");
        }
    }
    let library: std::collections::HashSet<String> = run
        .fixtures
        .iter()
        .filter(|fixture| fixture.library.is_some())
        .map(|fixture| fixture.name.clone())
        .collect();
    let rename = |name: &mut String| {
        if !library.contains(name.as_str()) {
            *name = format!("{label}/{name}");
        }
    };
    for step in &mut run.steps {
        step.fixtures.iter_mut().for_each(rename);
    }
    for fixture in &mut run.fixtures {
        rename(&mut fixture.name);
        fixture.uses.iter_mut().for_each(rename);
        if let Some(path) = &mut fixture.path {
            *path = Utf8PathBuf::from(format!("{label}/{path}"));
        }
    }
}

/// Removes `prefix` from the file paths of a run.
fn strip_prefix(run: &mut Run, prefix: &str) {
    let strip = |uri: &mut String| {
        if let Some(rest) = uri.strip_prefix(prefix) {
            *uri = rest.to_owned();
        }
    };
    let messages = &mut run.messages;
    messages
        .sources
        .iter_mut()
        .for_each(|source| strip(&mut source.uri));
    for document in &mut messages.documents {
        if let Some(uri) = &mut document.uri {
            strip(uri);
        }
    }
    messages
        .pickles
        .iter_mut()
        .for_each(|pickle| strip(&mut pickle.uri));
    for error in &mut messages.parse_errors {
        if let Some(uri) = &mut error.source.uri {
            strip(uri);
        }
    }
}
