//! The import graph of a project's Python and TypeScript code, and the import rule:
//! steps call only code from their own folder.

mod python;
mod source;
mod typescript;

pub use source::{Declared, Method, Source, definition_source, fixture_types, support_code};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::{FileKind, Language, Project, SourceFile};
use kanon_diagnostics::Diagnostic;

/// One import statement (or `require`, or dynamic `import()`), as found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    /// The importing file, relative to the project root.
    pub file: Utf8PathBuf,
    /// 1-based line of the import.
    pub line: u32,
    /// The module as written: `lending.service`, `.rules`, `../domain/rules`.
    pub specifier: String,
    /// The project file it resolves to, or `None` for a library or a module outside the project.
    pub target: Option<Utf8PathBuf>,
    /// Imports only types: `import type`, or an import under `if TYPE_CHECKING:`.
    pub type_only: bool,
}

/// Every import in the project's code, with what each resolves to.
#[derive(Clone, Debug, Default)]
pub struct ImportGraph {
    pub imports: Vec<Import>,
}

/// An import as the parsers report it, before resolution.
pub(crate) struct Found {
    pub line: u32,
    pub specifier: String,
    /// Candidate modules, tried in order; Python's `from a import b` may name module `a.b` or `a`.
    pub candidates: Vec<String>,
    pub level: u32,
    pub type_only: bool,
}

impl ImportGraph {
    /// Parses every code file in the project. Files that do not parse are reported and skipped.
    #[must_use]
    pub fn build(project: &Project) -> (Self, Vec<Diagnostic>) {
        let known: BTreeSet<&Utf8Path> = project
            .files
            .iter()
            .map(|file| file.path.as_path())
            .collect();
        let resolver = typescript::resolver();
        let roots = python::import_roots(&known);
        let mut imports = Vec::new();
        let mut diagnostics = Vec::new();
        for file in &project.files {
            let FileKind::Code(language) = file.kind else {
                continue;
            };
            let Ok(text) = fs::read_to_string(project.root.join(&file.path)) else {
                continue;
            };
            let parsed = match language {
                Language::Python => python::imports(&text),
                Language::TypeScript => typescript::imports(&file.path, &text),
            };
            let found = match parsed {
                Ok(found) => found,
                Err((line, message)) => {
                    diagnostics.push(
                        Diagnostic::new("syntax-error", file.path.clone(), message).at_line(line),
                    );
                    continue;
                }
            };
            for import in found {
                let target = match language {
                    Language::Python => {
                        python::resolve(project, &known, &roots, &file.path, &import)
                    }
                    Language::TypeScript => typescript::resolve(
                        &resolver,
                        project,
                        &known,
                        &file.path,
                        &import.specifier,
                    ),
                };
                imports.push(Import {
                    file: file.path.clone(),
                    line: import.line,
                    specifier: import.specifier,
                    target,
                    type_only: import.type_only,
                });
            }
        }
        (Self { imports }, diagnostics)
    }

    /// For each folder, the other folders its code imports, worked out from imports between
    /// code files. Scenarios, steps and fixtures are left out.
    #[must_use]
    pub fn folder_edges(&self, project: &Project) -> BTreeMap<Utf8PathBuf, BTreeSet<Utf8PathBuf>> {
        let files = files_by_path(project);
        let mut edges: BTreeMap<Utf8PathBuf, BTreeSet<Utf8PathBuf>> = BTreeMap::new();
        for import in &self.imports {
            let (Some(from), Some(to)) = (
                files.get(import.file.as_path()),
                import.target.as_deref().and_then(|t| files.get(t)),
            ) else {
                continue;
            };
            if from.test.is_some() || to.test.is_some() || from.folder() == to.folder() {
                continue;
            }
            edges
                .entry(from.folder().to_owned())
                .or_default()
                .insert(to.folder().to_owned());
        }
        edges
    }
}

fn files_by_path(project: &Project) -> HashMap<&Utf8Path, &SourceFile> {
    project
        .files
        .iter()
        .map(|file| (file.path.as_path(), file))
        .collect()
}

/// Steps and fixtures call only code from their own folder, or a declared entry point: what the
/// project exposes is there for anyone to use, as its users do. Types, interfaces and fixtures
/// from elsewhere are allowed, and so are libraries.
#[must_use]
pub fn check_step_imports(project: &Project, graph: &ImportGraph) -> Vec<Diagnostic> {
    let files = files_by_path(project);
    let mut diagnostics = Vec::new();
    for import in &graph.imports {
        let Some(from) = files.get(import.file.as_path()) else {
            continue;
        };
        let Some(test) = &from.test else { continue };
        let Some(to) = import
            .target
            .as_deref()
            .and_then(|target| files.get(target))
        else {
            continue;
        };
        let entry_point =
            project.entry_point(to.folder()).is_some() || project.entry_point(&to.path).is_some();
        if import.type_only || to.test.is_some() || to.folder() == test.owner || entry_point {
            continue;
        }
        diagnostics.push(
            Diagnostic::new(
                "step-imports",
                import.file.clone(),
                format!(
                    "Steps call only code from their own folder ({}): {} is in {}.",
                    test.owner,
                    import.specifier,
                    to.folder()
                ),
            )
            .at_line(import.line),
        );
    }
    diagnostics
}

/// 1-based line of a byte offset.
#[allow(
    clippy::naive_bytecount,
    reason = "files are small; no extra dependency"
)]
pub(crate) fn line_of(text: &str, offset: usize) -> u32 {
    let end = offset.min(text.len());
    u32::try_from(
        text.as_bytes()[..end]
            .iter()
            .filter(|byte| **byte == b'\n')
            .count()
            + 1,
    )
    .unwrap_or(u32::MAX)
}

/// A module's doc comment: its docstring (PEP 257) in Python, its comment tagged
/// `@packageDocumentation` in TypeScript.
#[must_use]
pub fn module_doc_comment(project: &Project, path: &Utf8Path) -> Option<String> {
    let text = fs::read_to_string(project.root.join(path)).ok()?;
    match path.extension()? {
        "py" | "pyi" => python::module_docstring(&text),
        _ => typescript::package_documentation(&text),
    }
}

/// A folder's doc comment: the module docstring of its `__init__.py` (PEP 257), or the `TSDoc`
/// comment tagged `@packageDocumentation` in its `index.ts`.
#[must_use]
pub fn folder_doc_comment(project: &Project, folder: &Utf8Path) -> Option<String> {
    let python = project.root.join(folder).join("__init__.py");
    if let Ok(text) = fs::read_to_string(&python) {
        return python::module_docstring(&text);
    }
    for name in ["index.ts", "index.tsx", "index.js"] {
        if let Ok(text) = fs::read_to_string(project.root.join(folder).join(name)) {
            return typescript::package_documentation(&text);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::fs;

    use kanon_configuration::Configuration;

    use super::*;

    fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(dir.path().canonicalize().unwrap()).unwrap();
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        (dir, Project::load(root, Configuration::default()))
    }

    fn messages(project: &Project) -> Vec<String> {
        let (graph, errors) = ImportGraph::build(project);
        assert_eq!(errors, []);
        check_step_imports(project, &graph)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn python_steps_may_import_their_own_folder_types_and_fixtures() {
        let (_dir, project) = project(&[
            ("src/lending/__init__.py", ""),
            (
                "src/lending/service.py",
                "from lending.domain import rules\n",
            ),
            ("src/lending/domain/__init__.py", ""),
            ("src/lending/domain/rules.py", ""),
            (
                "src/lending/domain/__tests__/conftest.py",
                "import pytest\n",
            ),
            (
                "src/lending/__tests__/unit/lending_steps.py",
                "import pytest\nfrom lending import service\nfrom lending.domain.__tests__.conftest import *\nfrom typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    from lending.domain.rules import Rule\nfrom lending.domain import rules\n",
            ),
        ]);
        assert_eq!(
            messages(&project),
            [
                "src/lending/__tests__/unit/lending_steps.py:7: step-imports: Steps call only code from their own folder (src/lending): lending.domain is in src/lending/domain."
            ]
        );
        let (graph, _) = ImportGraph::build(&project);
        let edges = graph.folder_edges(&project);
        assert_eq!(
            edges[Utf8Path::new("src/lending")],
            BTreeSet::from([Utf8PathBuf::from("src/lending/domain")])
        );
    }

    #[test]
    fn steps_may_import_an_entry_point() {
        let (_dir, mut project) = project(&[
            ("src/app/__init__.py", ""),
            ("src/app/api/__init__.py", "def serve() -> None: ...\n"),
            ("src/app/cli/__init__.py", ""),
            (
                "src/app/cli/__tests__/integration/steps.py",
                "from app.api import serve\n",
            ),
        ]);
        assert_eq!(messages(&project).len(), 1);
        project
            .configuration
            .entry_points
            .push(kanon_configuration::EntryPoint {
                name: "API".into(),
                path: "src/app/api".into(),
                interface_docs: None,
            });
        assert_eq!(messages(&project), Vec::<String>::new());
    }

    #[test]
    fn steps_may_import_an_entry_point_that_is_a_file() {
        let (_dir, mut project) = project(&[
            ("src/app/__init__.py", ""),
            ("src/app/tools/__init__.py", ""),
            ("src/app/tools/cli.py", "def main() -> None: ...\n"),
            ("src/app/web/__init__.py", ""),
            (
                "src/app/web/__tests__/integration/steps.py",
                "from app.tools.cli import main\n",
            ),
        ]);
        assert_eq!(messages(&project).len(), 1);
        project
            .configuration
            .entry_points
            .push(kanon_configuration::EntryPoint {
                name: "Command line".into(),
                path: "src/app/tools/cli.py".into(),
                interface_docs: None,
            });
        assert_eq!(messages(&project), Vec::<String>::new());
    }

    #[test]
    fn python_relative_imports() {
        let (_dir, project) = project(&[
            ("src/app/__init__.py", ""),
            ("src/app/a.py", ""),
            ("src/app/sub/__init__.py", ""),
            (
                "src/app/sub/__tests__/unit/steps.py",
                "from ....a import x\nfrom .... import a\nfrom . import conftest\n",
            ),
        ]);
        assert_eq!(
            messages(&project),
            [
                "src/app/sub/__tests__/unit/steps.py:1: step-imports: Steps call only code from their own folder (src/app/sub): ....a is in src/app.",
                "src/app/sub/__tests__/unit/steps.py:2: step-imports: Steps call only code from their own folder (src/app/sub): .... is in src/app.",
            ]
        );
    }

    #[test]
    fn typescript_steps_may_import_their_own_folder_and_types() {
        let (_dir, project) = project(&[
            (
                "src/lending/service.ts",
                "import { rules } from './domain/rules';\nexport const x = 1;\n",
            ),
            (
                "src/lending/domain/rules.ts",
                "export const rules = 1; export type Rule = number;\n",
            ),
            (
                "src/lending/__tests__/unit/lending.steps.ts",
                "import { test } from 'vitest';\nimport { x } from '../../service';\nimport type { Rule } from '../../domain/rules';\nimport { type Rule as R } from '../../domain/rules';\nimport { rules } from '../../domain/rules.js';\nconst m = await import('../../domain/rules');\n",
            ),
        ]);
        assert_eq!(
            messages(&project),
            [
                "src/lending/__tests__/unit/lending.steps.ts:5: step-imports: Steps call only code from their own folder (src/lending): ../../domain/rules.js is in src/lending/domain.",
                "src/lending/__tests__/unit/lending.steps.ts:6: step-imports: Steps call only code from their own folder (src/lending): ../../domain/rules is in src/lending/domain.",
            ]
        );
    }

    #[test]
    fn reports_files_that_do_not_parse() {
        let (_dir, project) = project(&[("src/a.py", "def (:\n")]);
        let (_graph, errors) = ImportGraph::build(&project);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].rule, "syntax-error");
    }
}
