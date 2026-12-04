use std::collections::BTreeMap;

use camino::{Utf8Path, Utf8PathBuf};
use kanon_diagnostics::Diagnostic;
use serde::Serialize;

use crate::{Configuration, ConfigurationError};

/// A host language Kanon supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Python,
    TypeScript,
}

impl Language {
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "py" | "pyi" => Some(Self::Python),
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::TypeScript),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Code(Language),
    Feature,
    Readme,
    Other,
}

/// The test level a scenario's subfolder sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Unit,
    Integration,
}

impl Level {
    #[must_use]
    pub fn folder_name(self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Integration => "integration",
        }
    }
}

/// Where a file inside a tests folder sits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TestFile {
    /// The code folder the tests folder sits in.
    pub owner: Utf8PathBuf,
    /// The level subfolder, or `None` for a file directly in the tests folder (shared by both levels).
    pub level: Option<Level>,
    /// The first subfolder when it is not a level, such as `__tests__/e2e/`.
    pub unknown_subfolder: Option<String>,
    /// Whether the file sits in a tests folder inside another one.
    pub nested: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SourceFile {
    /// Path relative to the project root, with `/` separators.
    pub path: Utf8PathBuf,
    pub kind: FileKind,
    /// Set when the file is inside a tests folder.
    pub test: Option<TestFile>,
}

impl SourceFile {
    /// The folder this file belongs to as a unit: its own folder, or for a file in a tests
    /// folder, the folder the tests folder sits in.
    #[must_use]
    pub fn folder(&self) -> &Utf8Path {
        match &self.test {
            Some(test) => &test.owner,
            None => self.path.parent().unwrap_or(Utf8Path::new("")),
        }
    }
}

/// A source folder and the files directly in it: the unit of a unit test.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    pub path: Utf8PathBuf,
    /// Code files directly in the folder.
    pub code: Vec<Utf8PathBuf>,
    /// `.feature` files in the folder's tests folder.
    pub features: Vec<Utf8PathBuf>,
    /// Step definitions and fixtures in the folder's tests folder.
    pub test_code: Vec<Utf8PathBuf>,
    pub readme: Option<Utf8PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Project {
    pub root: Utf8PathBuf,
    pub configuration: Configuration,
    /// Every file under the source folder, sorted by path.
    pub files: Vec<SourceFile>,
}

impl Project {
    /// Finds the configuration from `start` and reads the source folder.
    pub fn discover(start: &Utf8Path) -> Result<Self, ConfigurationError> {
        let (root, configuration) = Configuration::find(start)?;
        Ok(Self::load(root, configuration))
    }

    #[must_use]
    pub fn load(root: Utf8PathBuf, configuration: Configuration) -> Self {
        let source = root.join(&configuration.source);
        let mut files = Vec::new();
        if source.is_dir() {
            let walk = ignore::WalkBuilder::new(&source)
                .require_git(false)
                .filter_entry(|entry| {
                    !matches!(
                        entry.file_name().to_str(),
                        Some("__pycache__" | "node_modules")
                    )
                })
                .build();
            for entry in walk.flatten() {
                if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                    continue;
                }
                let Some(absolute) = Utf8Path::from_path(entry.path()) else {
                    continue;
                };
                let Ok(relative) = absolute.strip_prefix(&root) else {
                    continue;
                };
                files.push(classify(relative, &configuration.tests));
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Self {
            root,
            configuration,
            files,
        }
    }

    /// Every folder holding code or scenarios, keyed by path.
    #[must_use]
    pub fn folders(&self) -> BTreeMap<Utf8PathBuf, Folder> {
        let mut folders: BTreeMap<Utf8PathBuf, Folder> = BTreeMap::new();
        for file in &self.files {
            let path = file.folder().to_owned();
            let folder = folders.entry(path.clone()).or_insert_with(|| Folder {
                path,
                ..Folder::default()
            });
            match (file.kind, file.test.is_some()) {
                // A .feature file outside a tests folder belongs to its own folder's page.
                (FileKind::Feature, _) => folder.features.push(file.path.clone()),
                (FileKind::Code(_), true) => folder.test_code.push(file.path.clone()),
                (FileKind::Code(_), false) => folder.code.push(file.path.clone()),
                (FileKind::Readme, false) => folder.readme = Some(file.path.clone()),
                _ => {}
            }
        }
        folders
    }

    /// The declared entry point at `path`: a folder, or a file such as a command's module.
    #[must_use]
    pub fn entry_point(&self, path: &Utf8Path) -> Option<&crate::EntryPoint> {
        self.configuration
            .entry_points
            .iter()
            .find(|entry| entry.path == path)
    }

    /// Checks the layout rules: what a tests folder may hold, where scenarios sit, and that
    /// declared entry points exist.
    #[must_use]
    pub fn check_layout(&self) -> Vec<Diagnostic> {
        let tests = &self.configuration.tests;
        let mut diagnostics = Vec::new();
        for file in &self.files {
            let Some(test) = &file.test else { continue };
            if test.nested {
                diagnostics.push(Diagnostic::new(
                    "tests-folder-content",
                    file.path.clone(),
                    format!("A {tests} folder cannot hold another {tests} folder."),
                ));
            } else if let Some(subfolder) = &test.unknown_subfolder {
                diagnostics.push(Diagnostic::new(
                    "tests-folder-content",
                    file.path.clone(),
                    format!("{tests}/{subfolder}/ is not a test level: use {tests}/unit/ or {tests}/integration/."),
                ));
            } else {
                match file.kind {
                    FileKind::Code(_) => {}
                    FileKind::Feature if test.level.is_some() => {}
                    FileKind::Feature => diagnostics.push(Diagnostic::new(
                        "scenario-level",
                        file.path.clone(),
                        format!("A .feature file goes in {tests}/unit/ or {tests}/integration/, which sets its level."),
                    )),
                    FileKind::Readme | FileKind::Other => diagnostics.push(Diagnostic::new(
                        "tests-folder-content",
                        file.path.clone(),
                        format!("A {tests} folder holds only .feature files, step definitions and fixtures."),
                    )),
                }
            }
        }
        for entry in &self.configuration.entry_points {
            if !self.root.join(&entry.path).exists() {
                diagnostics.push(Diagnostic::new(
                    "entry-point-missing",
                    "kanon.toml",
                    format!(
                        "The entry point \"{}\" is declared at {}, which does not exist.",
                        entry.name, entry.path
                    ),
                ));
            }
        }
        diagnostics
    }
}

fn classify(path: &Utf8Path, tests: &str) -> SourceFile {
    let path = Utf8PathBuf::from(path.as_str().replace('\\', "/"));
    let kind = match (path.file_name(), path.extension()) {
        (Some("README.md"), _) => FileKind::Readme,
        (_, Some("feature")) => FileKind::Feature,
        (_, Some(extension)) => {
            Language::from_extension(extension).map_or(FileKind::Other, FileKind::Code)
        }
        _ => FileKind::Other,
    };
    let components: Vec<&str> = path.iter().collect();
    let test = components
        .iter()
        .position(|part| *part == tests)
        .map(|index| {
            let owner: Utf8PathBuf = components[..index].iter().collect();
            // The parts between the tests folder and the file name.
            let inside = &components[index + 1..components.len() - 1];
            let nested = inside.contains(&tests);
            let (level, unknown_subfolder) = match inside.first() {
                None => (None, None),
                Some(&"unit") => (Some(Level::Unit), None),
                Some(&"integration") => (Some(Level::Integration), None),
                Some(other) => (None, Some((*other).to_owned())),
            };
            TestFile {
                owner,
                level,
                unknown_subfolder,
                nested,
            }
        });
    SourceFile { path, kind, test }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn project(files: &[&str], configuration: &str) -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(dir.path().to_owned()).unwrap();
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let configuration = Configuration::parse(configuration, "kanon.toml".into()).unwrap();
        (dir, Project::load(root, configuration))
    }

    #[test]
    fn a_file_in_a_level_subfolder_belongs_to_the_folder_above_the_tests_folder() {
        let file = classify(
            "src/lending/__tests__/unit/fees.feature".into(),
            "__tests__",
        );
        assert_eq!(file.kind, FileKind::Feature);
        assert_eq!(file.folder(), "src/lending");
        assert_eq!(file.test.unwrap().level, Some(Level::Unit));
    }

    #[test]
    fn folders_gather_code_scenarios_and_readme() {
        let (_dir, project) = project(
            &[
                "src/lending/service.py",
                "src/lending/README.md",
                "src/lending/__tests__/conftest.py",
                "src/lending/__tests__/unit/lending.feature",
            ],
            "",
        );
        let folders = project.folders();
        let lending = &folders[Utf8Path::new("src/lending")];
        assert_eq!(lending.code, ["src/lending/service.py"]);
        assert_eq!(
            lending.features,
            ["src/lending/__tests__/unit/lending.feature"]
        );
        assert_eq!(lending.test_code, ["src/lending/__tests__/conftest.py"]);
        assert_eq!(
            lending.readme.as_deref(),
            Some(Utf8Path::new("src/lending/README.md"))
        );
    }

    #[test]
    fn layout_rules() {
        let (_dir, project) = project(
            &[
                "src/a/__tests__/a.feature",
                "src/a/__tests__/e2e/b.feature",
                "src/a/__tests__/unit/notes.txt",
                "src/a/__tests__/unit/ok.feature",
            ],
            "[[entrypoint]]\nname = \"CLI\"\npath = \"src/cli\"\n",
        );
        let rules: Vec<String> = project
            .check_layout()
            .iter()
            .map(|diagnostic| format!("{} {}", diagnostic.rule, diagnostic.path))
            .collect();
        assert_eq!(
            rules,
            [
                "scenario-level src/a/__tests__/a.feature",
                "tests-folder-content src/a/__tests__/e2e/b.feature",
                "tests-folder-content src/a/__tests__/unit/notes.txt",
                "entry-point-missing kanon.toml",
            ]
        );
    }
}
