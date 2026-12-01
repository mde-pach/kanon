//! Receives scenarios parsed by Cucumber's official Gherkin parser, as Cucumber Messages.
//!
//! The types follow the official message schema (cucumber/messages, `messages.schema.json`)
//! field for field, with no fields of Kanon's own. Only the messages the core reads are
//! modelled; other envelope types are ignored when read.

mod messages;

pub use messages::*;

/// Every message read from an ndjson stream, as written by the official parsers and runners.
#[derive(Clone, Debug, Default)]
pub struct Messages {
    pub sources: Vec<Source>,
    pub documents: Vec<GherkinDocument>,
    pub pickles: Vec<Pickle>,
    pub parse_errors: Vec<ParseError>,
    pub step_definitions: Vec<StepDefinition>,
    pub test_cases: Vec<TestCase>,
    pub test_case_started: Vec<TestCaseStarted>,
    pub test_step_finished: Vec<TestStepFinished>,
    pub test_run_finished: Option<TestRunFinished>,
}

impl Messages {
    /// Reads newline-delimited JSON envelopes. Blank lines are skipped.
    pub fn from_ndjson(text: &str) -> Result<Self, serde_json::Error> {
        let mut messages = Self::default();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            messages.push(serde_json::from_str(line)?);
        }
        Ok(messages)
    }

    pub fn push(&mut self, envelope: Envelope) {
        let Envelope {
            source,
            gherkin_document,
            pickle,
            parse_error,
            step_definition,
            test_case,
            test_case_started,
            test_step_finished,
            test_run_finished,
        } = envelope;
        self.sources.extend(source);
        self.documents.extend(gherkin_document);
        self.pickles.extend(pickle);
        self.parse_errors.extend(parse_error);
        self.step_definitions.extend(step_definition);
        self.test_cases.extend(test_case);
        self.test_case_started.extend(test_case_started);
        self.test_step_finished.extend(test_step_finished);
        if test_run_finished.is_some() {
            self.test_run_finished = test_run_finished;
        }
    }

    pub fn extend(&mut self, other: Self) {
        self.sources.extend(other.sources);
        self.documents.extend(other.documents);
        self.pickles.extend(other.pickles);
        self.parse_errors.extend(other.parse_errors);
        self.step_definitions.extend(other.step_definitions);
        self.test_cases.extend(other.test_cases);
        self.test_case_started.extend(other.test_case_started);
        self.test_step_finished.extend(other.test_step_finished);
        if other.test_run_finished.is_some() {
            self.test_run_finished = other.test_run_finished;
        }
    }

    /// The document parsed from `uri`.
    #[must_use]
    pub fn document(&self, uri: &str) -> Option<&GherkinDocument> {
        self.documents
            .iter()
            .find(|document| document.uri.as_deref() == Some(uri))
    }

    /// The pickles compiled from `uri`, in order.
    pub fn pickles_of<'a>(&'a self, uri: &'a str) -> impl Iterator<Item = &'a Pickle> + 'a {
        self.pickles.iter().filter(move |pickle| pickle.uri == uri)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Output of @cucumber/gherkin 43.0.0 for one tagged scenario.
    const NDJSON: &str = r#"{"source":{"data":"Feature: A\n  @adr-0001\n  Scenario: B\n    Given c\n","uri":"a.feature","mediaType":"text/x.cucumber.gherkin+plain"}}
{"gherkinDocument":{"feature":{"tags":[],"location":{"line":1,"column":1},"language":"en","keyword":"Feature","name":"A","description":"","children":[{"scenario":{"id":"2","tags":[{"location":{"line":2,"column":3},"name":"@adr-0001","id":"1"}],"location":{"line":3,"column":3},"keyword":"Scenario","name":"B","description":"","steps":[{"id":"0","location":{"line":4,"column":5},"keyword":"Given ","keywordType":"Context","text":"c"}],"examples":[]}}]},"comments":[],"uri":"a.feature"}}
{"pickle":{"id":"4","uri":"a.feature","location":{"line":3,"column":3},"astNodeIds":["2"],"tags":[{"name":"@adr-0001","astNodeId":"1"}],"name":"B","language":"en","steps":[{"id":"3","text":"c","type":"Context","astNodeIds":["0"]}]}}
"#;

    #[test]
    fn reads_the_official_parser_output() {
        let messages = Messages::from_ndjson(NDJSON).unwrap();
        let document = messages.document("a.feature").unwrap();
        let feature = document.feature.as_ref().unwrap();
        let FeatureChild {
            scenario: Some(scenario),
            ..
        } = &feature.children[0]
        else {
            panic!("expected a scenario");
        };
        assert_eq!(scenario.tags[0].name, "@adr-0001");
        assert_eq!(
            scenario.steps[0].keyword_type,
            Some(StepKeywordType::Context)
        );
        let pickle = messages.pickles_of("a.feature").next().unwrap();
        assert_eq!(pickle.tags[0].name, "@adr-0001");
    }
}
