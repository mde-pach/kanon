# 0007 Code never names a decision

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

A decision record explains why the code is the way it is. The link to it could sit in the code it explains, or in the scenarios that show it in action. Decisions change and get superseded, and links scattered in code are not checked when that happens. Where should the link between a decision and the project live?

## Considered Options

* Comments naming the decision in source code
* Tags in scenarios only

## Decision Outcome

Chosen option: "Tags in scenarios only", because references in code go stale when decisions change.

A scenario names the decision it implements with an `@adr-NNNN` tag, in a `.feature` file at any level. Source code, step definitions, fixtures and doc comments never name a decision record, and a check refuses one that does. Every record that is not superseded must be tagged by at least one scenario, and a tag pointing at a superseded record fails.

### Consequences

* Good, because a decision that no scenario shows is found, and so is a scenario still enforcing an abandoned decision.
* Bad, because a reader of the code finds the decision only through the scenarios or the generated pages.

## Scenarios tagged @adr-0007 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [An accepted decision that no scenario shows fails](../../compatibility/features/index.md#an-accepted-decision-that-no-scenario-shows-fails)
- [Tags are checked against the decisions they name](../../compatibility/features/index.md#tags-are-checked-against-the-decisions-they-name)
- [A decision named in code fails](../../compatibility/features/index.md#a-decision-named-in-code-fails)

