---
status: accepted
date: 2026-12-01
---

# Doc comments are optional, checked when present

## Context and Problem Statement

Doc comments sit beside the code they describe, but nothing fails when they go wrong. Requiring one on every function produces comments written only to satisfy the rule. Should doc comments be required, and how are they kept true?

## Considered Options

* Required on every public symbol
* Optional and unchecked
* Optional but checked

## Decision Outcome

Chosen option: "Optional but checked", because a comment written only to satisfy a rule adds nothing.

Where a doc comment exists, an existing linter checks it against the signature. Python docstrings (PEP 257) are checked by pydoclint: the arguments, returns and raises sections must match the signature. TSDoc comments are checked by eslint-plugin-jsdoc's `check-param-names`, which matches `@param` names to the parameters.

### Consequences

* Good, because a doc comment cannot describe arguments that no longer exist.
* Bad, because the checks cannot tell whether a description is still right. That rests on the comment sitting next to the code it describes, and on the change showing in review.
