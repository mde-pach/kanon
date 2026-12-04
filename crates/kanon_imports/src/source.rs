//! The code of a step definition or a fixture, read from its file at the line the test run
//! reports, without its doc comment: the documentation shows that comment above the code.

use std::fs;

use camino::Utf8Path;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    CallExpression, ClassElement, Declaration, Expression, ExpressionStatement,
    MethodDefinitionKind, ObjectProperty, Statement, TSSignature, TSType,
};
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

/// Code in a tests folder that is neither a step definition nor a fixture: a class, a function
/// or, in TypeScript, an interface or a type, as its file has it, doc comment included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    pub name: String,
    /// Its file, relative to the project's root.
    pub path: String,
    /// A class's methods, each by its place in `code`, constructors aside.
    pub methods: Vec<Method>,
    /// Its doc comment, which `code` leaves out: the page shows it as text.
    pub doc: Option<String>,
    pub line: u32,
    pub language: &'static str,
    pub code: String,
}

/// A method of a class, by the bytes of `Declared::code` it spans, its comments and decorators
/// included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

/// The support code of a file of a tests folder: its top-level classes, and its functions without
/// decorators, in Python; its classes, functions, interfaces and types in TypeScript.
#[must_use]
pub fn support_code(root: &Utf8Path, path: &str) -> Vec<Declared> {
    let file = root.join(path);
    let Ok(text) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    match file.extension() {
        Some("py" | "pyi") => python_support(&text),
        Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
            typescript_support(&file, &text)
        }
        _ => Vec::new(),
    }
    .into_iter()
    .map(|declared| Declared {
        path: path.to_owned(),
        ..declared
    })
    .collect()
}

fn python_support(text: &str) -> Vec<Declared> {
    let Ok(parsed) = ruff_python_parser::parse_module(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for statement in &parsed.syntax().body {
        let (name, range) = match statement {
            Stmt::FunctionDef(function) if function.decorator_list.is_empty() => {
                (function.name.to_string(), function.range())
            }
            // A class is support code with its decorators, such as `@dataclass`: decorators
            // mark fixtures and step definitions only on functions.
            Stmt::ClassDef(class) => (
                class.name.to_string(),
                class
                    .decorator_list
                    .first()
                    .map_or(class.range(), |decorator| {
                        ruff_text_size::TextRange::new(
                            decorator.range().start(),
                            class.range().end(),
                        )
                    }),
            ),
            _ => continue,
        };
        let (start, end) = (range.start().to_usize(), range.end().to_usize());
        // The docstring, as text; the code is shown without its lines.
        let body = match statement {
            Stmt::FunctionDef(function) => &function.body,
            Stmt::ClassDef(class) => &class.body,
            _ => continue,
        };
        let (doc, removed) = match body.first() {
            Some(Stmt::Expr(expression)) => match expression.value.as_ref() {
                Expr::StringLiteral(literal) => {
                    let from = text[..expression.range().start().to_usize()]
                        .rfind('\n')
                        .map_or(0, |index| index + 1);
                    let mut to = text[expression.range().end().to_usize()..]
                        .find('\n')
                        .map_or(text.len(), |index| {
                            expression.range().end().to_usize() + index + 1
                        });
                    // The blank line that set it apart goes with it.
                    if let Some(next) = text[to..].find('\n')
                        && text[to..to + next].trim().is_empty()
                    {
                        to += next + 1;
                    }
                    (
                        Some(clean_docstring(literal.value.to_str())),
                        Some((from, to)),
                    )
                }
                _ => (None, None),
            },
            _ => (None, None),
        };
        // Offsets in the code once the docstring's lines are out.
        let shift = |at: usize| match removed {
            Some((from, to)) if at >= to => at - (to - from),
            _ => at,
        };
        let code = match removed {
            Some((from, to)) => format!("{}{}", &text[start..from], &text[to.min(end)..end]),
            None => text[start..end].to_owned(),
        };
        let methods = match statement {
            Stmt::ClassDef(class) => class
                .body
                .iter()
                .filter_map(|member| match member {
                    Stmt::FunctionDef(function) if function.name.as_str() != "__init__" => {
                        let from = function
                            .decorator_list
                            .first()
                            .map_or(function.range().start(), |decorator| {
                                decorator.range().start()
                            })
                            .to_usize();
                        Some(Method {
                            name: function.name.to_string(),
                            start: shift(with_comments(text, from, "#")) - start,
                            end: shift(function.range().end().to_usize()) - start,
                        })
                    }
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        out.push(Declared {
            path: String::new(),
            methods,
            doc,
            name,
            line: line_of(text, start),
            language: "python",
            code: code.trim_end().to_owned(),
        });
    }
    out
}

/// A docstring's text, as `inspect.cleandoc` gives it: its first line, then the others without
/// their common indentation.
fn clean_docstring(value: &str) -> String {
    let mut lines = value.lines();
    let first = lines.next().unwrap_or_default().trim();
    let rest: Vec<&str> = lines.collect();
    let indent = rest
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut out = vec![first.to_owned()];
    out.extend(
        rest.iter()
            .map(|line| line.get(indent..).unwrap_or_default().trim_end().to_owned()),
    );
    out.join("\n").trim().to_owned()
}

/// A `/** … */` comment's text, without its delimiters and the `*` that open its lines.
fn clean_doc_comment(comment: &str) -> String {
    let inner = comment
        .trim()
        .trim_start_matches("/**")
        .trim_end_matches("*/");
    inner
        .lines()
        .map(|line| {
            let line = line.trim_start();
            line.strip_prefix("* ")
                .or_else(|| line.strip_prefix('*'))
                .unwrap_or(line)
                .trim_end()
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// Whether `text` holds `name` as a whole identifier.
fn mentions_word(text: &str, name: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(part)
            && !text[at + name.len()..].chars().next().is_some_and(part)
    })
}

/// Where the comment lines right above `start` begin, each starting with `marker`: they belong
/// to what follows them.
fn with_comments(text: &str, start: usize, marker: &str) -> usize {
    let line = text[..start].rfind('\n').map_or(0, |index| index + 1);
    let mut at = line;
    while at > 0 {
        let previous = text[..at - 1].rfind('\n').map_or(0, |index| index + 1);
        if !text[previous..at - 1].trim_start().starts_with(marker) {
            break;
        }
        at = previous;
    }
    if at == line { start } else { at }
}

/// Where the doc comment right above `start` begins, or `start` when there is none.
fn with_doc_comment(text: &str, start: usize) -> usize {
    let before = text[..start].trim_end();
    if !before.ends_with("*/") {
        return start;
    }
    match before.rfind("/**") {
        Some(open) => text[..open].rfind('\n').map_or(0, |index| index + 1),
        None => start,
    }
}

fn typescript_support(file: &Utf8Path, text: &str) -> Vec<Declared> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(file.as_std_path()).unwrap_or_default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let mut out = Vec::new();
    let body = &parsed.program.body;
    for (index, statement) in body.iter().enumerate() {
        let Some((name, span)) = typescript_declared(statement) else {
            continue;
        };
        // The doc comment, as text; the code starts at the declaration's own line.
        let commented = with_doc_comment(text, span.start as usize);
        let start = text[..span.start as usize]
            .rfind('\n')
            .map_or(0, |index| index + 1)
            .max(commented);
        let doc = (commented < start)
            .then(|| clean_doc_comment(&text[commented..start]))
            .filter(|doc| !doc.is_empty());
        // A constant's test doubles are wired in by the calls right after it, such as
        // `vi.mock(…)`: they are part of it.
        let mut end = span.end as usize;
        if matches!(statement, Statement::VariableDeclaration(_)) {
            for next in &body[index + 1..] {
                let Statement::ExpressionStatement(call) = next else {
                    break;
                };
                if !mentions_word(
                    &text[call.span.start as usize..call.span.end as usize],
                    &name,
                ) {
                    break;
                }
                end = call.span.end as usize;
            }
        }
        out.push(Declared {
            path: String::new(),
            methods: typescript_methods(text, statement, start),
            doc,
            name,
            line: line_of(text, start),
            language: "typescript",
            code: text[start..end].trim_end().to_owned(),
        });
    }
    out
}

/// The name and span of what a statement declares, when it is support code.
fn typescript_declared(statement: &Statement<'_>) -> Option<(String, oxc_span::Span)> {
    let (name, span) = match statement {
        Statement::ExportDeclaration(export) => {
            (declaration_name(&export.declaration), export.span)
        }
        Statement::ClassDeclaration(class) => {
            (class.id.as_ref().map(|id| id.name.to_string()), class.span)
        }
        Statement::FunctionDeclaration(function) => (
            function.id.as_ref().map(|id| id.name.to_string()),
            function.span,
        ),
        Statement::TSInterfaceDeclaration(interface) => {
            (Some(interface.id.name.to_string()), interface.span)
        }
        Statement::TSTypeAliasDeclaration(alias) => (Some(alias.id.name.to_string()), alias.span),
        // A constant the tests share, such as test doubles; not `test.extend(…)`, which defines
        // fixtures, shown as such.
        Statement::VariableDeclaration(variable) => {
            let [declarator] = variable.declarations.as_slice() else {
                return None;
            };
            let defines_fixtures = matches!(
                &declarator.init,
                Some(Expression::CallExpression(call))
                    if matches!(&call.callee, Expression::StaticMemberExpression(member)
                        if member.property.name == "extend")
            );
            if defines_fixtures {
                return None;
            }
            (
                declarator
                    .id
                    .get_binding_identifier()
                    .map(|id| id.name.to_string()),
                variable.span,
            )
        }
        _ => return None,
    };
    Some((name?, span))
}

/// A class's methods, constructors aside, by their place in its code from `start`.
fn typescript_methods(text: &str, statement: &Statement<'_>, start: usize) -> Vec<Method> {
    let class = match statement {
        Statement::ClassDeclaration(class) => &**class,
        Statement::ExportDeclaration(export) => match &export.declaration {
            Declaration::ClassDeclaration(class) => &**class,
            _ => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    class
        .body
        .body
        .iter()
        .filter_map(|element| match element {
            ClassElement::MethodDefinition(method)
                if method.kind != MethodDefinitionKind::Constructor =>
            {
                Some(Method {
                    name: method.key.static_name()?.as_str()?.to_owned(),
                    start: with_comments(
                        text,
                        with_doc_comment(text, method.span.start as usize),
                        "//",
                    ) - start,
                    end: method.span.end as usize - start,
                })
            }
            _ => None,
        })
        .collect()
}

fn declaration_name(declaration: &Declaration<'_>) -> Option<String> {
    match declaration {
        Declaration::ClassDeclaration(class) => class.id.as_ref().map(|id| id.name.to_string()),
        Declaration::FunctionDeclaration(function) => {
            function.id.as_ref().map(|id| id.name.to_string())
        }
        Declaration::TSInterfaceDeclaration(interface) => Some(interface.id.name.to_string()),
        Declaration::TSTypeAliasDeclaration(alias) => Some(alias.id.name.to_string()),
        _ => None,
    }
}

struct Extend<'t> {
    text: &'t str,
    types: Vec<(String, String)>,
}

impl<'a> Visit<'a> for Extend<'_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let is_extend = matches!(&call.callee, Expression::StaticMemberExpression(member) if member.property.name == "extend");
        if let (true, Some(arguments)) = (is_extend, &call.type_arguments)
            && let Some(TSType::TSTypeLiteral(literal)) = arguments.params.first()
        {
            for member in &literal.members {
                if let TSSignature::TSPropertySignature(property) = member
                    && let (Some(name), Some(annotation)) =
                        (property.key.static_name(), &property.type_annotation)
                {
                    let span = annotation.type_annotation.span();
                    self.types.push((
                        name.as_str().unwrap_or_default().to_owned(),
                        self.text[span.start as usize..span.end as usize].to_owned(),
                    ));
                }
            }
        }
        walk::walk_call_expression(self, call);
    }
}

/// The type of each fixture a TypeScript file declares with `test.extend<{ name: Type }>(…)`.
#[must_use]
pub fn fixture_types(root: &Utf8Path, path: &str) -> Vec<(String, String)> {
    let file = root.join(path);
    let Ok(text) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    if !matches!(file.extension(), Some("ts" | "tsx" | "mts" | "cts")) {
        return Vec::new();
    }
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(file.as_std_path()).unwrap_or_default();
    let parsed = Parser::new(&allocator, &text, source_type).parse();
    let mut extend = Extend {
        text: &text,
        types: Vec::new(),
    };
    extend.visit_program(&parsed.program);
    extend.types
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
    fn support_code_and_fixture_types() {
        let root = std::env::temp_dir().join("kanon-support-code");
        let root = Utf8Path::from_path(&root).unwrap();
        fs::create_dir_all(root).unwrap();
        fs::write(
            root.join("fixtures.ts"),
            "import { test as base } from 'vitest';\n\n/** Keeps books. */\nexport class Shelf {\n  books: string[] = [];\n}\n\ninterface Results {\n  found?: string;\n}\n\nexport const test = base.extend<{ shelf: Shelf; results: Results }>({\n  shelf: async ({}, use) => use(new Shelf()),\n});\n",
        )
        .unwrap();
        fs::write(
            root.join("conftest.py"),
            "import pytest\nfrom dataclasses import dataclass\n\n\nclass Shelf:\n    \"\"\"Keeps books.\"\"\"\n\n\n@dataclass\nclass Book:\n    title: str\n\n\n@pytest.fixture\ndef shelf() -> Shelf:\n    return Shelf()\n",
        )
        .unwrap();
        let typescript: Vec<(String, u32)> = support_code(root, "fixtures.ts")
            .into_iter()
            .map(|declaration| (declaration.name, declaration.line))
            .collect();
        assert_eq!(
            typescript,
            [("Shelf".to_owned(), 4), ("Results".to_owned(), 8)]
        );
        // Its doc comment is text of its own; the code starts at the declaration.
        let shelf = &support_code(root, "fixtures.ts")[0];
        assert_eq!(shelf.doc.as_deref(), Some("Keeps books."));
        assert!(shelf.code.starts_with("export class Shelf"));
        let shelf = &support_code(root, "conftest.py")[0];
        assert_eq!(shelf.doc.as_deref(), Some("Keeps books."));
        assert_eq!(shelf.code, "class Shelf:");
        // A decorated class is support code, its decorator included; a fixture is not.
        let python: Vec<(String, String)> = support_code(root, "conftest.py")
            .into_iter()
            .map(|declaration| (declaration.name, declaration.code))
            .collect();
        assert_eq!(python[0].0, "Shelf");
        assert_eq!(
            python[1],
            (
                "Book".to_owned(),
                "@dataclass\nclass Book:\n    title: str".to_owned()
            )
        );
        assert_eq!(python.len(), 2);
        assert_eq!(
            fixture_types(root, "fixtures.ts"),
            [
                ("shelf".to_owned(), "Shelf".to_owned()),
                ("results".to_owned(), "Results".to_owned())
            ]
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
