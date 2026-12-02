# 0010 Gherkin is parsed only by Cucumber's official parsers

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

Kanon's Rust core needs the scenarios for its checks and pages, while the wrappers run them. Cucumber has no official parser in Rust. The community crate, cucumber-rs `gherkin`, makes no claim to pass Cucumber's official `testdata`, produces no Pickles, and has a known Scenario Outline quirk. Where are `.feature` files parsed?

## Considered Options

* cucumber-rs `gherkin` in the core
* The official parsers in the wrappers, with Cucumber Messages handed to the core

## Decision Outcome

Chosen option: "The official parsers in the wrappers, with Cucumber Messages handed to the core", because the checks and the pages then see exactly what the test run saw.

The Python wrapper parses with `gherkin-official` and the Node wrapper with `@cucumber/gherkin`. Each hands the core a GherkinDocument for each file and the Pickles compiled from it, as Cucumber Messages. The `kanon_gherkin` crate receives them using the official message schema as is, with no fields of Kanon's own. Step matching also uses the official Cucumber Expressions packages on each side.

### Consequences

* Good, because Python and TypeScript projects get the same parse of the same `.feature` file.
* Bad, because `kanon check` runs through the installed Python or Node package, so it needs one of those runtimes.

## Scenarios tagged @adr-0010 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [A syntax error is reported as the official parser words it](../../compatibility/features/index.md#a-syntax-error-is-reported-as-the-official-parser-words-it)
- [Keywords in another language](../../compatibility/features/index.md#keywords-in-another-language)

