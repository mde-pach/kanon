//! Joins the runs of several test runners into one, for a project whose scenarios run in
//! more than one runner, such as a Python backend and a TypeScript frontend.
//!
//! Each feature file is taken from the first run that ran it. Ids are prefixed with the run's
//! position, since each runner numbers its messages on its own.

use std::collections::BTreeSet;

use kanon_gherkin::{
    Background, FeatureChild, GherkinDocument, Messages, RuleChild, Scenario, Step, Tag,
};

use crate::run::Run;
use crate::site::PagesError;

/// Joins passing runs. Fails if any run did not pass.
pub fn join(runs: Vec<Run>) -> Result<Run, PagesError> {
    let mut joined = Run::default();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for (index, mut run) in runs.into_iter().enumerate() {
        if !run.passed() {
            return Err(PagesError::RunNotPassed);
        }
        let prefix = format!("{index}/");
        namespace(&mut run, &prefix);
        let uris: BTreeSet<String> = run
            .messages
            .documents
            .iter()
            .filter_map(|document| document.uri.clone())
            .filter(|uri| !taken.contains(uri))
            .collect();
        take(&mut joined, run, &uris);
        taken.extend(uris);
    }
    joined.messages.test_run_finished = Some(kanon_gherkin::TestRunFinished {
        success: true,
        message: None,
    });
    Ok(joined)
}

/// Moves into `joined` what `run` holds about the feature files in `uris`.
fn take(joined: &mut Run, run: Run, uris: &BTreeSet<String>) {
    let messages = run.messages;
    let pickles: BTreeSet<String> = messages
        .pickles
        .iter()
        .filter(|pickle| uris.contains(&pickle.uri))
        .map(|pickle| pickle.id.clone())
        .collect();
    let cases: BTreeSet<String> = messages
        .test_cases
        .iter()
        .filter(|case| pickles.contains(&case.pickle_id))
        .map(|case| case.id.clone())
        .collect();
    let started: BTreeSet<String> = messages
        .test_case_started
        .iter()
        .filter(|start| cases.contains(&start.test_case_id))
        .map(|start| start.id.clone())
        .collect();
    let definitions: BTreeSet<String> = messages
        .test_cases
        .iter()
        .filter(|case| cases.contains(&case.id))
        .flat_map(|case| &case.test_steps)
        .flat_map(|step| step.step_definition_ids.iter().flatten())
        .cloned()
        .collect();
    let target = &mut joined.messages;
    target.sources.extend(
        messages
            .sources
            .into_iter()
            .filter(|source| uris.contains(&source.uri)),
    );
    target.documents.extend(
        messages
            .documents
            .into_iter()
            .filter(|document| document.uri.as_ref().is_some_and(|uri| uris.contains(uri))),
    );
    target.pickles.extend(
        messages
            .pickles
            .into_iter()
            .filter(|pickle| uris.contains(&pickle.uri)),
    );
    target.test_cases.extend(
        messages
            .test_cases
            .into_iter()
            .filter(|case| cases.contains(&case.id)),
    );
    target.test_case_started.extend(
        messages
            .test_case_started
            .into_iter()
            .filter(|start| started.contains(&start.id)),
    );
    target.test_step_finished.extend(
        messages
            .test_step_finished
            .into_iter()
            .filter(|finished| started.contains(&finished.test_case_started_id)),
    );
    target.step_definitions.extend(
        messages
            .step_definitions
            .into_iter()
            .filter(|definition| definitions.contains(&definition.id)),
    );
    joined.steps.extend(
        run.steps
            .into_iter()
            .filter(|step| definitions.contains(&step.step_definition_id)),
    );
    for fixture in run.fixtures {
        if !joined
            .fixtures
            .iter()
            .any(|other| other.name == fixture.name && other.path == fixture.path)
        {
            joined.fixtures.push(fixture);
        }
    }
}

fn namespace(run: &mut Run, prefix: &str) {
    let p = |id: &mut String| id.insert_str(0, prefix);
    let messages: &mut Messages = &mut run.messages;
    for document in &mut messages.documents {
        namespace_document(document, prefix);
    }
    for pickle in &mut messages.pickles {
        p(&mut pickle.id);
        pickle.ast_node_ids.iter_mut().for_each(p);
        for step in &mut pickle.steps {
            p(&mut step.id);
            step.ast_node_ids.iter_mut().for_each(p);
        }
        for tag in &mut pickle.tags {
            p(&mut tag.ast_node_id);
        }
    }
    for case in &mut messages.test_cases {
        p(&mut case.id);
        p(&mut case.pickle_id);
        for step in &mut case.test_steps {
            p(&mut step.id);
            if let Some(id) = &mut step.pickle_step_id {
                p(id);
            }
            if let Some(ids) = &mut step.step_definition_ids {
                ids.iter_mut().for_each(p);
            }
        }
    }
    for start in &mut messages.test_case_started {
        p(&mut start.id);
        p(&mut start.test_case_id);
    }
    for finished in &mut messages.test_step_finished {
        p(&mut finished.test_case_started_id);
        p(&mut finished.test_step_id);
    }
    for definition in &mut messages.step_definitions {
        p(&mut definition.id);
    }
    for step in &mut run.steps {
        p(&mut step.step_definition_id);
    }
}

fn namespace_document(document: &mut GherkinDocument, prefix: &str) {
    let Some(feature) = &mut document.feature else {
        return;
    };
    tags(&mut feature.tags, prefix);
    for FeatureChild {
        rule,
        background,
        scenario,
    } in &mut feature.children
    {
        if let Some(background) = background {
            namespace_background(background, prefix);
        }
        if let Some(scenario) = scenario {
            namespace_scenario(scenario, prefix);
        }
        if let Some(rule) = rule {
            rule.id.insert_str(0, prefix);
            tags(&mut rule.tags, prefix);
            for RuleChild {
                background,
                scenario,
            } in &mut rule.children
            {
                if let Some(background) = background {
                    namespace_background(background, prefix);
                }
                if let Some(scenario) = scenario {
                    namespace_scenario(scenario, prefix);
                }
            }
        }
    }
}

fn tags(tags: &mut [Tag], prefix: &str) {
    for tag in tags {
        tag.id.insert_str(0, prefix);
    }
}

fn steps(steps: &mut [Step], prefix: &str) {
    for step in steps {
        step.id.insert_str(0, prefix);
    }
}

fn namespace_background(background: &mut Background, prefix: &str) {
    background.id.insert_str(0, prefix);
    steps(&mut background.steps, prefix);
}

fn namespace_scenario(scenario: &mut Scenario, prefix: &str) {
    scenario.id.insert_str(0, prefix);
    tags(&mut scenario.tags, prefix);
    steps(&mut scenario.steps, prefix);
    for examples in &mut scenario.examples {
        examples.id.insert_str(0, prefix);
        tags(&mut examples.tags, prefix);
        if let Some(header) = &mut examples.table_header {
            header.id.insert_str(0, prefix);
        }
        for row in &mut examples.table_body {
            row.id.insert_str(0, prefix);
        }
    }
}
