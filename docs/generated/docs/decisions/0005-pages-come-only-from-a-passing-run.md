# 0005 Pages come only from a passing run

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

The generated pages show scenarios as the behaviour of the system. If pages are written while a scenario fails, they describe behaviour the system does not have. When should Kanon write the pages?

## Considered Options

* Write pages on every run
* Write pages only after a passing run

## Decision Outcome

Chosen option: "Write pages only after a passing run", because a page must never show behaviour the system does not have.

### Consequences

* Good, because every published page is backed by a run in which every scenario passed.
* Bad, because one failing scenario holds back the whole documentation until it is fixed.

## Scenarios tagged @adr-0005 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [A passing run writes the pages](../../compatibility/features/index.md#a-passing-run-writes-the-pages)
- [A failing run writes no pages](../../compatibility/features/index.md#a-failing-run-writes-no-pages)

