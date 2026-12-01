//! The Python binding to Kanon's core, imported as `kanon._kanon`.
#![allow(
    clippy::needless_pass_by_value,
    reason = "the binding tools hand over owned values"
)]

use pyo3::prelude::*;

#[pymodule]
mod _kanon {
    use camino::Utf8PathBuf;
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;

    fn path(cwd: &str) -> Utf8PathBuf {
        Utf8PathBuf::from(cwd)
    }

    /// The project root and its `.feature` files (relative to the root), or `None` when no
    /// `kanon.toml` is found.
    #[pyfunction]
    fn feature_files(cwd: &str) -> Option<(String, Vec<String>)> {
        let (root, files) = kanon::feature_files(&path(cwd)).ok()?;
        Some((
            root.into_string(),
            files.into_iter().map(Utf8PathBuf::into_string).collect(),
        ))
    }

    /// Runs a `kanon` command. Returns the exit code, standard output and standard error.
    /// `extra` is a JSON list of diagnostics found by the wrapper, such as doc comment checks.
    #[pyfunction]
    #[pyo3(signature = (argv, cwd, messages, extra = "[]"))]
    fn run(
        argv: Vec<String>,
        cwd: &str,
        messages: &str,
        extra: &str,
    ) -> PyResult<(i32, String, String)> {
        let extra = serde_json::from_str(extra)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let outcome = kanon::run(&argv, &path(cwd), messages, extra);
        Ok((outcome.code, outcome.stdout, outcome.stderr))
    }

    /// The project as JSON, or `None` when no `kanon.toml` is found.
    #[pyfunction]
    fn project(cwd: &str) -> Option<String> {
        kanon::project_json(&path(cwd)).ok()
    }

    /// Writes the documentation pages from a finished run, and returns the output folder.
    #[pyfunction]
    fn write_pages(cwd: &str, report: &str) -> PyResult<String> {
        kanon::write_pages(&path(cwd), report)
            .map(Utf8PathBuf::into_string)
            .map_err(PyValueError::new_err)
    }
}
