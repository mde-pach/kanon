use camino::Utf8PathBuf;
use kanon_gherkin::{Messages, TestStepResultStatus};
use serde::{Deserialize, Serialize};

/// What the test runner reports about a step definition, beyond Cucumber's `StepDefinition`
/// message. Kept apart so the message schema stays the official one.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct StepInfo {
    /// The `id` of the matching `StepDefinition` message.
    pub step_definition_id: String,
    /// `Given`, `When` or `Then`, as the definition declares it.
    pub keyword: String,
    /// Fixtures the step receives, by name.
    #[serde(default)]
    pub fixtures: Vec<String>,
    pub doc: Option<String>,
}

/// A fixture, as the test runner reports it.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct FixtureInfo {
    pub name: String,
    /// File defining it, relative to the project root. `None` for a library fixture.
    pub path: Option<Utf8PathBuf>,
    /// The line its definition starts at, in that file.
    #[serde(default)]
    pub line: Option<u32>,
    /// The runner's scope: `function`, `module`, `session`, `test`, `file`, `worker`.
    pub scope: Option<String>,
    /// Fixtures it depends on, by name.
    #[serde(default)]
    pub uses: Vec<String>,
    pub doc: Option<String>,
    /// The library that provides it, such as `pytest`.
    pub library: Option<String>,
    /// That library's documentation for it.
    pub library_docs: Option<String>,
}

/// One test run: the Cucumber Messages it produced, and what the runner knows of steps and fixtures.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub messages: Messages,
    pub steps: Vec<StepInfo>,
    pub fixtures: Vec<FixtureInfo>,
}

impl Run {
    /// Whether every scenario ran and every step passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        let finished = self
            .messages
            .test_run_finished
            .as_ref()
            .is_some_and(|finished| finished.success);
        let every_step = self
            .messages
            .test_step_finished
            .iter()
            .all(|step| step.test_step_result.status == TestStepResultStatus::Passed);
        let every_pickle = self.messages.pickles.iter().all(|pickle| {
            self.messages
                .test_cases
                .iter()
                .any(|case| case.pickle_id == pickle.id)
        });
        finished && every_step && every_pickle
    }
}
