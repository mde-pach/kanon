use std::fmt;
use std::fs;
use std::io;

use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};

/// Name of the configuration file, at the project root.
pub const CONFIGURATION_FILE: &str = "kanon.toml";

/// Where decision records live by default, relative to the project root.
pub const DECISIONS_FOLDER: &str = "docs/decisions";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    /// Folder holding the project's code, relative to the root.
    #[serde(default = "default_source")]
    pub source: Utf8PathBuf,
    /// Name of the folder that holds scenarios, step definitions and fixtures.
    #[serde(default = "default_tests")]
    pub tests: String,
    /// Hosts that count as local: integration scenarios may connect to them.
    #[serde(default = "default_local_hosts")]
    pub local_hosts: Vec<String>,
    /// Folder of the decision records, relative to the root. Like adr-tools' `.adr-dir`, it
    /// lets several repositories share one set of records.
    #[serde(default = "default_decisions")]
    pub decisions: Utf8PathBuf,
    /// Declared entry points, in their declared order.
    #[serde(default, rename = "entrypoint")]
    pub entry_points: Vec<EntryPoint>,
    #[serde(default)]
    pub docs: Docs,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EntryPoint {
    /// Page title in Reference.
    pub name: String,
    /// Folder of the entry point, relative to the root.
    pub path: Utf8PathBuf,
    /// Where the stack documents this entry point: a URL, a path or a command.
    pub interface_docs: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Docs {
    /// Folder the documentation model (`pages.json`) is written to.
    #[serde(default = "default_output")]
    pub output: Utf8PathBuf,
    /// Folders of custom documents, included as written.
    #[serde(default)]
    pub include: Vec<Utf8PathBuf>,
}

impl Default for Docs {
    fn default() -> Self {
        Self {
            output: default_output(),
            include: Vec::new(),
        }
    }
}

impl Default for Configuration {
    fn default() -> Self {
        toml::from_str("").expect("the empty configuration is valid")
    }
}

fn default_source() -> Utf8PathBuf {
    "src".into()
}

fn default_tests() -> String {
    "__tests__".into()
}

fn default_local_hosts() -> Vec<String> {
    vec!["localhost".into(), "127.0.0.1".into(), "::1".into()]
}

fn default_output() -> Utf8PathBuf {
    ".kanon".into()
}

fn default_decisions() -> Utf8PathBuf {
    DECISIONS_FOLDER.into()
}

#[derive(Debug)]
pub enum ConfigurationError {
    NotFound(Utf8PathBuf),
    Io(Utf8PathBuf, io::Error),
    Format(Utf8PathBuf, toml::de::Error),
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(start) => write!(
                f,
                "no {CONFIGURATION_FILE} found in {start} or any folder above it"
            ),
            Self::Io(path, error) => write!(f, "{path}: {error}"),
            Self::Format(path, error) => write!(f, "{path}: {error}"),
        }
    }
}

impl std::error::Error for ConfigurationError {}

impl Configuration {
    pub fn parse(text: &str, path: &Utf8Path) -> Result<Self, ConfigurationError> {
        toml::from_str(text).map_err(|error| ConfigurationError::Format(path.to_owned(), error))
    }

    /// Finds `kanon.toml` in `start` or the nearest folder above it, the way Cargo finds
    /// `Cargo.toml`. Returns the project root and its configuration.
    pub fn find(start: &Utf8Path) -> Result<(Utf8PathBuf, Self), ConfigurationError> {
        for folder in start.ancestors() {
            let path = folder.join(CONFIGURATION_FILE);
            match fs::read_to_string(&path) {
                Ok(text) => return Ok((folder.to_owned(), Self::parse(&text, &path)?)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(ConfigurationError::Io(path, error)),
            }
        }
        Err(ConfigurationError::NotFound(start.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_documented_example() {
        let text = r#"
source = "src"
tests = "__tests__"
local_hosts = ["localhost", "db"]

[[entrypoint]]
name = "Command line"
path = "src/lending/entrypoints"
interface_docs = "lending --help"

[docs]
output = ".kanon"
include = ["docs/guides"]
"#;
        let configuration = Configuration::parse(text, "kanon.toml".into()).unwrap();
        assert_eq!(configuration.local_hosts, ["localhost", "db"]);
        assert_eq!(configuration.entry_points[0].name, "Command line");
        assert_eq!(
            configuration.docs.include,
            [Utf8PathBuf::from("docs/guides")]
        );
    }

    #[test]
    fn every_option_has_a_default() {
        let configuration = Configuration::default();
        assert_eq!(configuration.source, "src");
        assert_eq!(configuration.tests, "__tests__");
        assert_eq!(configuration.entry_points, []);
    }

    #[test]
    fn refuses_unknown_options() {
        assert!(Configuration::parse("levels = []", "kanon.toml".into()).is_err());
    }
}
