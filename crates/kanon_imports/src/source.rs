//! The code of a step definition or a fixture, read from its file at the line the test run
//! reports, without its doc comment: the documentation shows that comment above the code.

use std::fs;

use camino::Utf8Path;
use oxc_allocator::Allocator;
use oxc_ast::ast::{ExpressionStatement, ObjectProperty};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use ruff_python_ast::{Expr, Stmt, StmtFunctionDef};
use ruff_text_size::Ranged;

use crate::line_of;

/// Code, and the language it is written in: `python` or `typescript`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub language: &'static str,
    pub code: String,
}

/// The definition that starts at `line` of `path`, relative to `root`: a Python function with
/// its decorators, or a TypeScript call (`Given('…', …)`) or object property (a `test.extend`
/// fixture). `None` when the file can't be read or nothing starts at that line.
#[must_use]
pub fn definition_source(root: &Utf8Path, path: &str, line: u32) -> Option<Source> {
    let file = root.join(path);
    let text = fs::read_to_string(&file).ok()?;
    match file.extension()? {
        "py" | "pyi" => python(&text, line).map(|code| Source {
            language: "python",
            code,
        }),
        "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
            typescript(&file, &text, line).map(|code| Source {
                language: "typescript",
                code,
            })
        }
        _ => None,
    }
}

fn python(text: &str, line: u32) -> Option<String> {
    let parsed = ruff_python_parser::parse_module(text).ok()?;
    let function = find_function(&parsed.syntax().body, text, line)?;
    let start = function
        .decorator_list
        .first()
        .map_or(function.start(), Ranged::start)
        .to_usize();
    let end = function.end().to_usize();
    // The docstring is left out: the page shows it already.
    let docstring = match function.body.first() {
        Some(Stmt::Expr(statement))
            if matches!(statement.value.as_ref(), Expr::StringLiteral(_)) =>
        {
            Some(statement.range())
        }
        _ => None,
    };
    let mut code = String::new();
    match docstring {
        Some(range) => {
            let from = text[..range.start().to_usize()]
                .rfind('\n')
                .map_or(0, |index| index + 1);
            let to = text[range.end().to_usize()..]
                .find('\n')
                .map_or(text.len(), |index| range.end().to_usize() + index + 1);
            code.push_str(&text[start..from]);
            code.push_str(&text[to..end]);
        }
        None => code.push_str(&text[start..end]),
    }
    Some(dedent(text, start, &code))
}

/// The function, at module level or in a class, whose first decorator or `def` is at `line`.
fn find_function<'a>(body: &'a [Stmt], text: &str, line: u32) -> Option<&'a StmtFunctionDef> {
    for statement in body {
        match statement {
            Stmt::FunctionDef(function) => {
                let start = function
                    .decorator_list
                    .first()
                    .map_or(function.start(), Ranged::start)
                    .to_usize();
                let def_line = line_of(text, function.start().to_usize());
                if line_of(text, start) == line || def_line == line {
                    return Some(function);
                }
            }
            Stmt::ClassDef(class) => {
                if let Some(found) = find_function(&class.body, text, line) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

struct Finder<'t> {
    text: &'t str,
    line: u32,
    found: Option<(usize, usize)>,
}

impl Finder<'_> {
    fn check(&mut self, start: u32, end: u32) {
        if self.found.is_none() && line_of(self.text, start as usize) == self.line {
            self.found = Some((start as usize, end as usize));
        }
    }
}

impl<'a> Visit<'a> for Finder<'_> {
    fn visit_expression_statement(&mut self, statement: &ExpressionStatement<'a>) {
        let span = statement.span();
        self.check(span.start, span.end);
        walk::walk_expression_statement(self, statement);
    }

    fn visit_object_property(&mut self, property: &ObjectProperty<'a>) {
        let span = property.span();
        self.check(span.start, span.end);
        walk::walk_object_property(self, property);
    }
}

fn typescript(file: &Utf8Path, text: &str, line: u32) -> Option<String> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(file.as_std_path()).unwrap_or_default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let mut finder = Finder {
        text,
        line,
        found: None,
    };
    finder.visit_program(&parsed.program);
    let (start, end) = finder.found?;
    Some(dedent(text, start, &text[start..end]))
}

/// Removes the indentation the code had in its file, keeping its own.
fn dedent(text: &str, start: usize, code: &str) -> String {
    let column = start - text[..start].rfind('\n').map_or(0, |index| index + 1);
    code.lines()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                line.to_owned()
            } else {
                let indent = line.len() - line.trim_start().len();
                line[indent.min(column)..].to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_function_without_its_docstring() {
        let text = "import pytest\n\n\n@pytest.fixture\ndef cart() -> list[str]:\n    \"\"\"A new, empty cart.\n\n    More.\n    \"\"\"\n    return []\n";
        assert_eq!(
            python(text, 4).as_deref(),
            Some("@pytest.fixture\ndef cart() -> list[str]:\n    return []")
        );
    }

    #[test]
    fn typescript_call_and_property() {
        let text = "const it = test.extend({\n  /** A cart. */\n  cart: async ({}, use) => {\n    await use([]);\n  },\n});\n\nGiven('a new cart', ({ cart }) => {\n  cart.length = 0;\n});\n";
        let file = Utf8Path::new("steps.ts");
        assert_eq!(
            typescript(file, text, 3).as_deref(),
            Some("cart: async ({}, use) => {\n  await use([]);\n}")
        );
        assert_eq!(
            typescript(file, text, 8).as_deref(),
            Some("Given('a new cart', ({ cart }) => {\n  cart.length = 0;\n});")
        );
    }
}
