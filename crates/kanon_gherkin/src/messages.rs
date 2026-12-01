//! Message types, named and shaped as in `messages.schema.json` (cucumber/messages v35).

use serde::{Deserialize, Serialize};

/// One line of an ndjson message stream. Only the messages the core reads are kept.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    pub source: Option<Source>,
    pub gherkin_document: Option<GherkinDocument>,
    pub pickle: Option<Pickle>,
    pub parse_error: Option<ParseError>,
    pub step_definition: Option<StepDefinition>,
    pub test_case: Option<TestCase>,
    pub test_case_started: Option<TestCaseStarted>,
    pub test_step_finished: Option<TestStepFinished>,
    pub test_run_finished: Option<TestRunFinished>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Location {
    pub line: u32,
    pub column: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum SourceMediaType {
    #[serde(rename = "text/x.cucumber.gherkin+plain")]
    GherkinPlain,
    #[serde(rename = "text/x.cucumber.gherkin+markdown")]
    GherkinMarkdown,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub uri: String,
    pub data: String,
    pub media_type: SourceMediaType,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceReference {
    pub uri: Option<String>,
    pub location: Option<Location>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ParseError {
    pub source: SourceReference,
    pub message: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GherkinDocument {
    pub uri: Option<String>,
    pub feature: Option<Feature>,
    pub comments: Vec<Comment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Comment {
    pub location: Location,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Feature {
    pub location: Location,
    pub tags: Vec<Tag>,
    pub language: String,
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub children: Vec<FeatureChild>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FeatureChild {
    pub rule: Option<Rule>,
    pub background: Option<Background>,
    pub scenario: Option<Scenario>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Rule {
    pub location: Location,
    pub tags: Vec<Tag>,
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub children: Vec<RuleChild>,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RuleChild {
    pub background: Option<Background>,
    pub scenario: Option<Scenario>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Background {
    pub location: Location,
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub steps: Vec<Step>,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Scenario {
    pub location: Location,
    pub tags: Vec<Tag>,
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub steps: Vec<Step>,
    pub examples: Vec<Examples>,
    pub id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum StepKeywordType {
    Unknown,
    Context,
    Action,
    Outcome,
    Conjunction,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub location: Location,
    pub keyword: String,
    pub keyword_type: Option<StepKeywordType>,
    pub text: String,
    pub doc_string: Option<DocString>,
    pub data_table: Option<DataTable>,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocString {
    pub location: Location,
    pub media_type: Option<String>,
    pub content: String,
    pub delimiter: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DataTable {
    pub location: Location,
    pub rows: Vec<TableRow>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Examples {
    pub location: Location,
    pub tags: Vec<Tag>,
    pub keyword: String,
    pub name: String,
    pub description: String,
    pub table_header: Option<TableRow>,
    pub table_body: Vec<TableRow>,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TableRow {
    pub location: Location,
    pub cells: Vec<TableCell>,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TableCell {
    pub location: Location,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Tag {
    pub location: Location,
    pub name: String,
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pickle {
    pub id: String,
    pub uri: String,
    pub location: Option<Location>,
    pub name: String,
    pub language: String,
    pub steps: Vec<PickleStep>,
    pub tags: Vec<PickleTag>,
    pub ast_node_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum PickleStepType {
    Unknown,
    Context,
    Action,
    Outcome,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickleStep {
    pub argument: Option<PickleStepArgument>,
    pub ast_node_ids: Vec<String>,
    pub id: String,
    #[serde(rename = "type")]
    pub kind: Option<PickleStepType>,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickleStepArgument {
    pub doc_string: Option<PickleDocString>,
    pub data_table: Option<PickleTable>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickleDocString {
    pub media_type: Option<String>,
    pub content: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PickleTable {
    pub rows: Vec<PickleTableRow>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PickleTableRow {
    pub cells: Vec<PickleTableCell>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PickleTableCell {
    pub value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickleTag {
    pub name: String,
    pub ast_node_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StepDefinitionPatternType {
    CucumberExpression,
    RegularExpression,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StepDefinitionPattern {
    pub source: String,
    #[serde(rename = "type")]
    pub kind: StepDefinitionPatternType,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepDefinition {
    pub id: String,
    pub pattern: StepDefinitionPattern,
    pub source_reference: SourceReference,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestCase {
    pub id: String,
    pub pickle_id: String,
    pub test_steps: Vec<TestStep>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestStep {
    pub hook_id: Option<String>,
    pub id: String,
    pub pickle_step_id: Option<String>,
    pub step_definition_ids: Option<Vec<String>>,
    pub step_match_arguments_lists: Option<Vec<StepMatchArgumentsList>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepMatchArgumentsList {
    pub step_match_arguments: Vec<StepMatchArgument>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepMatchArgument {
    pub group: Group,
    pub parameter_type_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Group {
    pub children: Option<Vec<Group>>,
    pub start: Option<u32>,
    pub value: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Timestamp {
    pub seconds: i64,
    pub nanos: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestCaseStarted {
    pub attempt: u32,
    pub id: String,
    pub test_case_id: String,
    pub timestamp: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TestStepResultStatus {
    Unknown,
    Passed,
    Skipped,
    Pending,
    Undefined,
    Ambiguous,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TestStepResult {
    pub status: TestStepResultStatus,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestStepFinished {
    pub test_case_started_id: String,
    pub test_step_id: String,
    pub test_step_result: TestStepResult,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TestRunFinished {
    pub success: bool,
    pub message: Option<String>,
}
