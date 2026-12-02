# 0001 Every test is a Gherkin scenario

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

A test usually holds both what the system must do and how that is checked, in the same code. When the implementation is refactored, the test is rewritten with it, and the expectation it stated can change without anyone noticing. Such tests are also hard to read as documentation. How should a project using Kanon write its tests?

## Considered Options

* Plain test functions beside Gherkin scenarios
* Gherkin scenarios only

## Decision Outcome

Chosen option: "Gherkin scenarios only", because the expectation stays readable and the implementation can change without touching it.

Every test, at every level, is a scenario in a `.feature` file. Step definitions and fixtures hold the implementation. The same `.feature` file and step text run in Python (pytest with pytest-bdd) and in TypeScript (vitest or Jest), with steps matched by Cucumber Expressions.

### Consequences

* Good, because the tests are the documentation of behaviour, and the generated pages are built from them.
* Good, because refactoring changes step definitions, not the `.feature` file.
* Bad, because every test needs step definitions, which is more code than a plain test function.

## Scenarios tagged @adr-0001 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [A feature file runs without being registered](../../compatibility/features/index.md#a-feature-file-runs-without-being-registered)
- [A step with no definition fails](../../compatibility/features/index.md#a-step-with-no-definition-fails)
- [Given and Then with the same text are different steps](../../compatibility/features/index.md#given-and-then-with-the-same-text-are-different-steps)
- [Background, Rule and Scenario Outline](../../compatibility/features/index.md#background-rule-and-scenario-outline)
- [Data tables and doc strings](../../compatibility/features/index.md#data-tables-and-doc-strings)
- [Keywords in another language](../../compatibility/features/index.md#keywords-in-another-language)
- [Two definitions for the same step fail](../../compatibility/features/index.md#two-definitions-for-the-same-step-fail)
- [Scenarios at both levels, with shared fixtures](../../compatibility/features/index.md#scenarios-at-both-levels-with-shared-fixtures)
- [Files a tests folder cannot hold](../../compatibility/features/index.md#files-a-tests-folder-cannot-hold)
- [A declared entry point must exist](../../compatibility/features/index.md#a-declared-entry-point-must-exist)

