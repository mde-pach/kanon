# Kanon

**Documentation that can't drift from the code.**

> **Status:** early development. Nothing is released yet.

## The problem

Most project documentation is written next to the code, not from it. A README, a wiki page or a comment states how the system behaves, and stays right only as long as someone remembers to update it. Nothing fails when it goes wrong, so it goes wrong quietly. Readers can't tell which pages still hold, so they stop trusting all of them.

## The idea

Kanon builds a project's documentation only from material that something keeps true. A behaviour is described by an example that runs. A rule about the project's structure is a check that fails. A page is generated from those, and only when they all pass. When the code changes and a description no longer holds, the result is a failure, not a stale page.

The concepts below each exist for that reason.

## Concepts

### Scenarios: behaviour described by examples that run

A scenario describes one behaviour as a short example in plain language, using Gherkin's *Given / When / Then* form:

```gherkin
Scenario: A member at the loan limit is refused
  Given Ada holds 3 books
  When Ada asks to borrow "Dune"
  Then the loan is refused
```

Behind each line sits a small piece of code that performs it. The scenario runs as a test, so it can't keep describing behaviour the system no longer has.

In Kanon, **every test is a scenario**. The `.feature` file says what the system promises; the code behind the steps says how it is checked. That split matters: when the implementation is refactored, only the steps change, and the promise stays exactly as it was written.

When one rule has many cases, a single scenario takes a table of examples instead of being repeated:

```gherkin
Scenario Outline: The late fee depends on how late the book is
  Given a loan due on 2026-03-01
  When the book comes back on <returned>
  Then the fee is <fee>

  Examples:
    | returned   | fee   |
    | 2026-03-05 | 1.00  |
    | 2026-06-01 | 10.00 |
```

The same `.feature` files run unchanged in Python and in TypeScript, on each language's usual test runner.

### Scenarios live beside the code they describe

Each folder of code keeps its scenarios in a `__tests__` folder next to it. Documentation of a part of the system sits with that part, so it is found when the code is read and moves when the code moves. A scenario cannot outlive the code it describes without someone noticing.

### Two levels: a part alone, or a part with its neighbours

A **unit** scenario checks one folder of code on its own: the files directly in it, not its subfolders, which count as other folders. What it receives from other parts of the project is replaced by stand-ins, and it opens no network connection at all. When it fails, the cause is in that folder.

An **integration** scenario checks the same folder working with the real code around it. When it fails, the cause is in how the parts fit together.

Scenarios written at an entry point (a command, an HTTP route, a page) are integration scenarios that use the system the way its users do. They describe the system from the outside.

Services the project does not run itself, such as an email provider, are always replaced. Integration scenarios may connect only to the hosts the project runs, such as its database. A test never depends on someone else's system being up.

### Decision records: why the code is the way it is

Code shows what a system does, never why it was built that way. A **decision record** is a short, dated note that answers one such question: what was decided, in what context, and what it costs. The common name for them is ADR, for *architecture decision record*. They live in `docs/decisions/` by default, written in the standard [MADR](https://adr.github.io/madr/) format, and a record is never rewritten: when a decision changes, a new record replaces it.

A decision on paper can be ignored. In Kanon, a decision is held true by the scenarios that show it in action. A scenario names the decision it implements with a tag, such as `@adr-0004`. From that link:

- a decision that no scenario shows yet fails the check, so no decision stays a mere intention;
- when a decision is replaced, every scenario still tagged with the old one fails, so behaviour built on an abandoned choice is found.

Source code never mentions a decision. Decisions change; references scattered in code would go stale. The link lives in the scenarios, which describe behaviour and are reviewed as such.

### Doc comments: optional, but never wrong about the signature

Functions and classes can carry the usual doc comments (Python docstrings, TSDoc). They are not required: a comment written only to satisfy a rule adds nothing. Where one exists, it is checked against the actual signature, so it can't describe arguments that no longer exist: in Python its arguments, returns and raises sections, in TypeScript its `@param` names.

### Boundaries are checked, not described

The conventions above only work if they hold everywhere. Written down as guidelines, they would be learned slowly and broken quietly. Kanon checks them instead, and fails with an error when one is crossed. Among them:

- a scenario's steps calling code outside its own folder;
- a unit scenario running real code from another folder;
- a test opening a connection to a service the project doesn't run;
- source code naming a decision;
- a tag pointing at a replaced decision, or a decision no scenario shows.

`kanon check` prints one line per violation, such as:

```text
src/shop/__tests__/unit/cart_steps.py:1: step-imports: Steps call only code from their own folder (src/shop): shop.pricing is in src/shop/pricing.
Found 1 violation.
```

### One documentation, generated

Everything above becomes one browsable documentation for the project: what it does, the examples that prove it, the steps and fixtures behind those examples, the decisions behind it, and the reference for its code. It is generated only from a run in which every scenario passes, so it can never show behaviour the system doesn't have. The project's README is its home page, and teams can add their own pages, such as guides, which are included as written. Kanon's packages are documented this way: the [Python package's site](https://mde-pach.github.io/kanon-py/) and the [TypeScript packages' site](https://mde-pach.github.io/kanon-ts/) show folder pages with their scenarios, steps and API.

## Packages

A single Rust core, in this repository, does the checks and arranges the pages. A package for
each language connects it to the test runner and the documentation tool:

- **Python**, with pytest and MkDocs: [getting started](https://mde-pach.github.io/kanon-py/docs/guides/getting-started/).
- **TypeScript**, with vitest or Jest and VitePress: [getting started](https://mde-pach.github.io/kanon-ts/docs/guides/getting-started).

[Packages](docs/guides/packages.md) covers a project that uses both.
