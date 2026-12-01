//! The project's configuration (`kanon.toml`), its folders, and the test level of each file.

mod configuration;
mod project;

pub use configuration::{Configuration, ConfigurationError, Docs, EntryPoint, CONFIGURATION_FILE, DECISIONS_FOLDER};
pub use project::{FileKind, Folder, Language, Level, Project, SourceFile, TestFile};
