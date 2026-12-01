//! The Node binding to Kanon's core, published as `@kanon/core`.
#![allow(
    clippy::needless_pass_by_value,
    reason = "the binding tools hand over owned values"
)]

use camino::Utf8PathBuf;
use napi::{Error, Result};
use napi_derive::napi;

/// The project root and its `.feature` files, relative to the root.
#[napi(object)]
pub struct FeatureFiles {
    pub root: String,
    pub files: Vec<String>,
}

/// What a command printed, and its exit code.
#[napi(object)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The project root and its `.feature` files, or `null` when no `kanon.toml` is found.
#[napi]
#[must_use]
pub fn feature_files(cwd: String) -> Option<FeatureFiles> {
    let (root, files) = kanon::feature_files(&Utf8PathBuf::from(cwd)).ok()?;
    Some(FeatureFiles {
        root: root.into_string(),
        files: files.into_iter().map(Utf8PathBuf::into_string).collect(),
    })
}

/// Runs a `kanon` command with the scenarios parsed into newline-delimited Cucumber Messages.
/// `extra` is a JSON list of diagnostics found by the package, such as doc comment checks.
#[napi]
pub fn run(
    argv: Vec<String>,
    cwd: String,
    messages: String,
    extra: Option<String>,
) -> Result<Outcome> {
    let extra = serde_json::from_str(extra.as_deref().unwrap_or("[]"))
        .map_err(|error| Error::from_reason(error.to_string()))?;
    let outcome = kanon::run(&argv, &Utf8PathBuf::from(cwd), &messages, extra);
    Ok(Outcome {
        code: outcome.code,
        stdout: outcome.stdout,
        stderr: outcome.stderr,
    })
}

/// The project as JSON, or `null` when no `kanon.toml` is found.
#[napi]
#[must_use]
pub fn project(cwd: String) -> Option<String> {
    kanon::project_json(&Utf8PathBuf::from(cwd)).ok()
}

/// Writes the documentation pages from a finished run, and returns the output folder.
#[napi]
pub fn write_pages(cwd: String, report: String) -> Result<String> {
    kanon::write_pages(&Utf8PathBuf::from(cwd), &report)
        .map(Utf8PathBuf::into_string)
        .map_err(Error::from_reason)
}
