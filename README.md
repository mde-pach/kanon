# Kanon

**Documentation that can't drift from the code.**

> **Status:** early development. Nothing is released yet.

## The problem

Most project documentation is written next to the code, not from it. A README, a wiki page or a comment states how the system behaves, and stays right only as long as someone remembers to update it. Nothing fails when it goes wrong, so it goes wrong quietly. Readers can't tell which pages still hold, so they stop trusting all of them.

## The idea

Kanon builds a project's documentation only from material that something keeps true. A behaviour is described by an example that runs. A rule about the project's structure is a check that fails. A page is generated from those, and only when they all pass. When the code changes and a description no longer holds, the result is a failure, not a stale page.

Each part of Kanon below exists for that reason.

## How it works

- **[Scenarios](docs/concepts/scenarios.md)**: every test is a Gherkin scenario, an example of one behaviour that runs as a test.
- **[Tests folders and levels](docs/concepts/tests-folders.md)**: scenarios live beside the code they describe, as unit or integration scenarios.
- **[Isolation](docs/concepts/isolation.md)**: a unit scenario runs only its own folder's code, steps call only their own folder, and no test reaches a service the project doesn't run.
- **[Entry points](docs/concepts/entry-points.md)**: where the outside world calls in, described from the outside.
- **[Decision records](docs/concepts/decisions.md)**: why the system is built the way it is, each decision held true by the scenarios that show it.
- **[Doc comments and documents](docs/concepts/doc-comments.md)**: optional, but never wrong about the code, with links that stay valid.
- **[Checks and the baseline](docs/concepts/checks.md)**: every rule is checked and fails when crossed; an existing project adopts Kanon one file at a time.
- **[The generated documentation](docs/concepts/documentation.md)**: what the system does, how it is built and how it is tested, generated only from a passing run.
- **[How Kanon is built](docs/concepts/architecture.md)**: a Rust core that reads the project, and a package per language that runs inside its test runner.

## Packages

A single Rust core, in this repository, does the checks and arranges the pages. A package for
each language connects it to the test runner and the documentation tool:

- **Python**, with pytest and MkDocs: [getting started](https://mde-pach.github.io/kanon-py/docs/guides/getting-started/).
- **TypeScript**, with vitest or Jest and VitePress: [getting started](https://mde-pach.github.io/kanon-ts/docs/guides/getting-started).

[A project in both languages](docs/guides/packages.md) explains how to run one project with both.
