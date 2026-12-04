use std::collections::BTreeSet;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_configuration::Project;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    CallExpression, ExportAllDeclaration, ExportFromDeclaration, Expression, ImportDeclaration,
    ImportDeclarationSpecifier, ImportExpression, TSImportEqualsDeclaration, TSModuleReference,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_resolver::{ResolveOptions, Resolver, TsconfigDiscovery};
use oxc_span::{GetSpan, SourceType};

use crate::{Found, line_of};

struct Collector<'t> {
    text: &'t str,
    found: Vec<Found>,
}

impl Collector<'_> {
    fn add(&mut self, offset: u32, specifier: &str, type_only: bool) {
        self.found.push(Found {
            line: line_of(self.text, offset as usize),
            specifier: specifier.to_owned(),
            candidates: Vec::new(),
            level: 0,
            type_only,
        });
    }
}

impl<'a> Visit<'a> for Collector<'_> {
    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        let all_types = it.specifiers.as_ref().is_some_and(|specifiers| {
            !specifiers.is_empty()
                && specifiers
                    .iter()
                    .all(|specifier| matches!(specifier, ImportDeclarationSpecifier::ImportSpecifier(s) if s.import_kind.is_type()))
        });
        self.add(
            it.span.start,
            it.source.value.as_str().unwrap_or_default(),
            it.import_kind.is_type() || all_types,
        );
    }

    fn visit_export_from_declaration(&mut self, it: &ExportFromDeclaration<'a>) {
        let all_types = !it.specifiers.is_empty()
            && it
                .specifiers
                .iter()
                .all(|specifier| specifier.export_kind.is_type());
        self.add(
            it.span.start,
            it.source.value.as_str().unwrap_or_default(),
            it.export_kind.is_type() || all_types,
        );
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        self.add(
            it.span.start,
            it.source.value.as_str().unwrap_or_default(),
            it.export_kind.is_type(),
        );
    }

    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        if let Expression::StringLiteral(source) = &it.source {
            self.add(
                it.span.start,
                source.value.as_str().unwrap_or_default(),
                false,
            );
        }
        walk::walk_import_expression(self, it);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Some(source) = it.common_js_require() {
            self.add(
                it.span().start,
                source.value.as_str().unwrap_or_default(),
                false,
            );
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_ts_import_equals_declaration(&mut self, it: &TSImportEqualsDeclaration<'a>) {
        if let TSModuleReference::ExternalModuleReference(reference) = &it.module_reference {
            self.add(
                it.span.start,
                reference.expression.value.as_str().unwrap_or_default(),
                it.import_kind.is_type(),
            );
        }
    }
}

pub(crate) fn imports(path: &Utf8Path, text: &str) -> Result<Vec<Found>, (u32, String)> {
    let source_type = SourceType::from_path(path.as_std_path()).unwrap_or_default();
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    if let Some(error) = parsed.diagnostics.iter().next() {
        let offset = error
            .labels
            .first()
            .map_or(0, |label| label.offset() as usize);
        return Err((line_of(text, offset), error.message.to_string()));
    }
    let mut collector = Collector {
        text,
        found: Vec::new(),
    };
    collector.visit_program(&parsed.program);
    Ok(collector.found)
}

/// Node's and TypeScript's own resolution, with `tsconfig.json` paths, through `oxc_resolver`.
pub(crate) fn resolver() -> Resolver {
    let strings = |items: &[&str]| {
        items
            .iter()
            .map(|item| (*item).to_owned())
            .collect::<Vec<_>>()
    };
    Resolver::new(ResolveOptions {
        tsconfig: Some(TsconfigDiscovery::Auto),
        extensions: strings(&[
            ".ts", ".tsx", ".mts", ".cts", ".d.ts", ".js", ".jsx", ".mjs", ".cjs", ".json",
        ]),
        extension_alias: vec![
            (".js".into(), strings(&[".ts", ".tsx", ".js"])),
            (".mjs".into(), strings(&[".mts", ".mjs"])),
            (".cjs".into(), strings(&[".cts", ".cjs"])),
        ],
        condition_names: strings(&["types", "import", "require", "node", "default"]),
        ..ResolveOptions::default()
    })
}

pub(crate) fn resolve(
    resolver: &Resolver,
    project: &Project,
    known: &BTreeSet<&Utf8Path>,
    file: &Utf8Path,
    specifier: &str,
) -> Option<Utf8PathBuf> {
    let resolution = resolver
        .resolve_file(project.root.join(file).as_std_path(), specifier)
        .ok()?;
    let absolute = Utf8PathBuf::from_path_buf(resolution.into_path_buf()).ok()?;
    let relative = absolute.strip_prefix(&project.root).ok()?.to_owned();
    known.contains(relative.as_path()).then_some(relative)
}

/// The text of the `/** ... */` comment that carries `@packageDocumentation`, without the tag.
/// `TSDoc`'s modifier tags, as its specification lists them.
const MODIFIER_TAGS: &[&str] = &[
    "@alpha",
    "@beta",
    "@eventProperty",
    "@experimental",
    "@internal",
    "@override",
    "@packageDocumentation",
    "@public",
    "@readonly",
    "@sealed",
    "@virtual",
];

pub(crate) fn package_documentation(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(start) = rest.find("/**") {
        let end = rest[start..].find("*/")? + start;
        let comment = &rest[start + 3..end];
        if comment.contains("@packageDocumentation") {
            // `TSDoc`'s modifier tags mark the comment; they are not part of its text.
            let lines: Vec<String> = comment
                .lines()
                .map(|line| line.trim().trim_start_matches('*').trim())
                .filter_map(|line| {
                    let words: Vec<&str> = line
                        .split(' ')
                        .filter(|word| !MODIFIER_TAGS.contains(word))
                        .collect();
                    let kept = words.join(" ");
                    (line.is_empty() || !kept.trim().is_empty()).then(|| kept.trim().to_owned())
                })
                .collect();
            return Some(lines.join("\n").trim().to_owned());
        }
        rest = &rest[end + 2..];
    }
    None
}

#[cfg(test)]
mod tests {
    use super::package_documentation;

    #[test]
    fn a_module_comment_without_its_modifier_tags() {
        let text = "/**\n * The native binding, typed. @internal\n *\n * Generated: do not edit.\n * @packageDocumentation\n */\nexport const x = 1;\n";
        assert_eq!(
            package_documentation(text).as_deref(),
            Some("The native binding, typed.\n\nGenerated: do not edit.")
        );
    }
}
