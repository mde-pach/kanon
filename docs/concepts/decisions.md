# Decision records

Code shows what a system does, never why it was built that way. A **decision record** answers one such question: what was decided, in what context, which options were considered, and what it costs. They are often called ADRs, for *architecture decision records*.

Kanon uses the [MADR](https://adr.github.io/madr/) format. Each record is a Markdown file named `NNNN-title.md`, in `docs/decisions/` or the folder `kanon.toml` names:

```markdown
---
status: accepted
date: 2026-05-12
---

# Late fees are capped at 5.00

## Context and Problem Statement

Members with a book months late never came back: the fee was more than the book.

## Considered Options

* 0.20 a day, uncapped
* 0.20 a day, capped at 5.00

## Decision Outcome

Chosen option: "0.20 a day, capped at 5.00", because an uncapped fee kept members from returning lost books.
```

## Recorded means accepted

A record is written once the decision is taken: its status is `accepted`. It is never edited afterwards. When the decision changes, a new record replaces it, and the old one's status becomes `superseded by ADR-NNNN`. The history of the project's reasoning stays readable, and nothing is decided in a draft that no one follows.

## Held true by scenarios

A decision on paper can be ignored. In Kanon, a decision is held true by the scenarios that show it in action. A scenario names the decision it implements with a tag:

```gherkin
@adr-0002
Feature: Late fees
```

From that link, Kanon checks:

- that every accepted decision is tagged by at least one scenario (`untagged-decision`), so no decision stays an intention;
- that no scenario is tagged with a superseded decision (`superseded-decision-tag`), so behaviour built on an abandoned choice is found when the decision changes;
- that every tag names a recorded decision (`unknown-decision-tag`);
- that each record has a status and a date, and that a superseded record names its successor (`decision-record`).

## Code never names a decision

Source code, step definitions and fixtures never mention a decision; the check named `decision-in-code` fails when they do. Decisions change, and references scattered through the code would go stale. The only link runs from a scenario to a decision, where it is reviewed together with the behaviour it explains.

In the [documentation](documentation.md), a Feature links to the decisions its scenarios are tagged with, and each decision lists the scenarios that show it.
