//! The project's configuration (`kanon.toml`), its folders, and the test level of each file.

mod configuration;
mod project;

pub use configuration::{
    CONFIGURATION_FILE, Configuration, ConfigurationError, DECISIONS_FOLDER, Docs, EntryPoint,
};
pub use project::{FileKind, Folder, Language, Level, Project, SourceFile, TestFile};
