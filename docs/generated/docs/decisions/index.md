# Decisions

## [0001 Every test is a Gherkin scenario](0001-every-test-is-a-gherkin-scenario.md) {: #adr-0001 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Gherkin scenarios only", because the expectation stays readable and the implementation can change without touching it.

## [0002 A recorded decision is accepted](0002-a-recorded-decision-is-accepted.md) {: #adr-0002 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Recorded means accepted", because every other status is a way for a record to describe what the project no longer does.

## [0003 Unit scenarios replace other folders](0003-unit-scenarios-replace-other-folders.md) {: #adr-0003 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Replace every other folder", because a failing unit scenario then points at its own folder.

## [0004 Outgoing connections are blocked](0004-outgoing-connections-are-blocked.md) {: #adr-0004 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Block outgoing, allow local", because a test must not depend on a service the project does not run.

## [0005 Pages come only from a passing run](0005-pages-come-only-from-a-passing-run.md) {: #adr-0005 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Write pages only after a passing run", because a page must never show behaviour the system does not have.

## [0006 Doc comments are optional, checked when present](0006-doc-comments-are-optional-checked-when-present.md) {: #adr-0006 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Optional but checked", because a comment written only to satisfy a rule adds nothing.

## [0007 Code never names a decision](0007-code-never-names-a-decision.md) {: #adr-0007 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "Tags in scenarios only", because references in code go stale when decisions change.

## [0008 One repository with a Rust core and a wrapper per language](0008-one-repository-with-a-rust-core-and-a-wrapper-per-language.md) {: #adr-0008 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "One Rust core with Python and TypeScript wrappers", because anything that reads the project without running it is then written once.

## [0009 Kanon is published as kanon on PyPI and under @kanon on npm](0009-kanon-is-published-as-kanon-on-pypi-and-under-kanon-on-npm.md) {: #adr-0009 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "One `kanon` distribution and an `@kanon` scope", because the command and the pytest plugin ship together as Tach does, and an npm scope groups related packages as `@swc`, `@biomejs` and `@vitest` do.

## [0010 Gherkin is parsed only by Cucumber's official parsers](0010-gherkin-is-parsed-only-by-cucumbers-official-parsers.md) {: #adr-0010 }

Accepted · 2026-12-01
{: .kanon-meta }

Chosen option: "The official parsers in the wrappers, with Cucumber Messages handed to the core", because the checks and the pages then see exactly what the test run saw.

