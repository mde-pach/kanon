use std::collections::BTreeSet;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::Project;
use ruff_python_ast::visitor::{Visitor, walk_stmt};
use ruff_python_ast::{Expr, Stmt};
use ruff_text_size::Ranged;

use crate::{Found, line_of};

struct Collector<'t> {
    text: &'t str,
    type_checking: u32,
    found: Vec<Found>,
}

fn is_type_checking(test: &Expr) -> bool {
    match test {
        Expr::Name(name) => name.id.as_str() == "TYPE_CHECKING",
        Expr::Attribute(attribute) => attribute.attr.as_str() == "TYPE_CHECKING",
        _ => false,
    }
}

impl<'a> Visitor<'a> for Collector<'_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let line = line_of(self.text, stmt.start().to_usize());
        let type_only = self.type_checking > 0;
        match stmt {
            Stmt::Import(import) => {
                for alias in &import.names {
                    let module = alias.name.as_str().to_owned();
                    self.found.push(Found {
                        line,
                        specifier: module.clone(),
                        candidates: vec![module],
                        level: 0,
                        type_only,
                    });
                }
            }
            Stmt::ImportFrom(import) => {
                let module = import
                    .module
                    .as_ref()
                    .map_or_default(|module| module.as_str().to_owned());
                let specifier = format!("{}{module}", ".".repeat(import.level as usize));
                for alias in &import.names {
                    let name = alias.name.as_str();
                    let mut candidates = Vec::new();
                    if name != "*" {
                        candidates.push(if module.is_empty() {
                            name.to_owned()
                        } else {
                            format!("{module}.{name}")
                        });
                    }
                    candidates.push(module.clone());
                    self.found.push(Found {
                        line,
                        specifier: specifier.clone(),
                        candidates,
                        level: import.level,
                        type_only,
                    });
                }
            }
            Stmt::If(statement) if is_type_checking(&statement.test) => {
                self.type_checking += 1;
                for inner in &statement.body {
                    self.visit_stmt(inner);
                }
                self.type_checking -= 1;
                for clause in &statement.elif_else_clauses {
                    for inner in &clause.body {
                        self.visit_stmt(inner);
                    }
                }
            }
            _ => walk_stmt(self, stmt),
        }
    }
}

pub(crate) fn imports(text: &str) -> Result<Vec<Found>, (u32, String)> {
    let parsed = ruff_python_parser::parse_module(text).map_err(|error| {
        (
            line_of(text, error.location.start().to_usize()),
            error.error.to_string(),
        )
    })?;
    let mut collector = Collector {
        text,
        type_checking: 0,
        found: Vec::new(),
    };
    for stmt in &parsed.syntax().body {
        collector.visit_stmt(stmt);
    }
    Ok(collector.found)
}

/// Resolves a module against the folders imports start from: the source folder, then the
/// folder above it (for a source folder that is itself a package).
/// The folders absolute imports start from: the folder above each top-level package, found by
/// walking up `__init__.py` files as Python does.
pub(crate) fn import_roots(known: &BTreeSet<&Utf8Path>) -> Vec<Utf8PathBuf> {
    let mut roots = BTreeSet::new();
    for path in known
        .iter()
        .filter(|path| path.file_name() == Some("__init__.py"))
    {
        let Some(mut package) = path.parent() else {
            continue;
        };
        while let Some(parent) = package.parent() {
            if !known.contains(parent.join("__init__.py").as_path()) {
                break;
            }
            package = parent;
        }
        if let Some(root) = package.parent() {
            roots.insert(root.to_owned());
        }
    }
    roots.into_iter().collect()
}

pub(crate) fn resolve(
    project: &Project,
    known: &BTreeSet<&Utf8Path>,
    roots: &[Utf8PathBuf],
    file: &Utf8Path,
    import: &Found,
) -> Option<Utf8PathBuf> {
    let bases: Vec<Utf8PathBuf> = if import.level > 0 {
        let mut base = file.parent()?.to_owned();
        for _ in 1..import.level {
            base = base.parent()?.to_owned();
        }
        vec![base]
    } else {
        let source = &project.configuration.source;
        let mut bases = vec![source.clone()];
        if let Some(parent) = source.parent() {
            bases.push(parent.to_owned());
        }
        bases.extend(
            roots
                .iter()
                .filter(|root| !bases.contains(root))
                .cloned()
                .collect::<Vec<_>>(),
        );
        bases
    };
    for candidate in &import.candidates {
        for base in &bases {
            let mut path = base.clone();
            for part in candidate.split('.').filter(|part| !part.is_empty()) {
                path.push(part);
            }
            let options = [
                path.with_extension("py"),
                path.with_extension("pyi"),
                path.join("__init__.py"),
                path.join("__init__.pyi"),
            ];
            let normalised =
                |option: &Utf8PathBuf| Utf8PathBuf::from(option.as_str().trim_start_matches("./"));
            if candidate.is_empty() {
                // `from . import x` where x is not a module: the package itself.
                let init = normalised(&base.join("__init__.py"));
                if known.contains(init.as_path()) {
                    return Some(init);
                }
                continue;
            }
            if let Some(found) = options
                .iter()
                .map(normalised)
                .find(|option| known.contains(option.as_path()))
            {
                return Some(found);
            }
        }
    }
    None
}

/// The module docstring, with its indentation removed as PEP 257 describes.
pub(crate) fn module_docstring(text: &str) -> Option<String> {
    let parsed = ruff_python_parser::parse_module(text).ok()?;
    let Some(Stmt::Expr(first)) = parsed.syntax().body.first() else {
        return None;
    };
    let Expr::StringLiteral(literal) = first.value.as_ref() else {
        return None;
    };
    Some(dedent(literal.value.to_str()))
}

fn dedent(docstring: &str) -> String {
    let lines: Vec<&str> = docstring.trim().lines().collect();
    let indent = lines
        .iter()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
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
