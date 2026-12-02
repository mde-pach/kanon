---
status: accepted
date: 2026-12-01
---

# Every test is a Gherkin scenario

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
