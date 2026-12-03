# Scenarios

In a project that uses Kanon, every test is a scenario: a short example of one behaviour, written in plain language with Gherkin's *Given / When / Then*, and run as a test.

```gherkin
Feature: Borrowing a book
  A member borrows a book that is on the shelf. The loan lasts 21 days.

  Scenario: A member borrows a book on the shelf
    Given a member "Ada"
    And "Dune" is on the shelf
    When Ada borrows "Dune"
    Then the loan is due on "2026-12-23"
```

## Why every test is a scenario

A description of behaviour stays true only if something fails when it stops being true. A scenario is both: it reads as documentation, and it runs as a test. Written this way, the tests *are* the description of the system, so there is no second description to fall behind.

It also separates what is promised from how it is checked. The `.feature` file holds the promise. The code that performs each step, the **step definitions**, holds the how. When the implementation changes, the step definitions change with it, and the promise stays as it was written, so a reader sees at once whether the behaviour itself changed.

## The parts of a scenario

- A **Feature** is one `.feature` file: a title, a description of the rule it covers, and its scenarios. Its description is shown as the rules of the Feature in the documentation.
- A **Scenario** is one example. A **Background** holds the steps every scenario of the Feature starts with. A **Rule** groups the scenarios of one business rule.
- A **Scenario Outline** describes many cases of one rule with an `Examples` table, instead of repeating the scenario:

  ```gherkin
  Scenario Outline: The fee grows with each day late
    Given a loan due on "2026-12-01"
    When it is returned <days> days late
    Then the fee is <fee>

    Examples:
      | days | fee  |
      | 1    | 0.20 |
      | 40   | 5.00 |
  ```

- A step may carry a **doc string** (a block of text, such as the expected output of a command) or a **data table**.
- **Tags**, such as `@adr-0002`, label a Feature or a scenario. Kanon gives one kind of tag a meaning: `@adr-NNNN` links a scenario to the [decision](decisions.md) it implements.

## Step definitions and fixtures

A step definition matches the text of a step with a [Cucumber Expression](https://github.com/cucumber/cucumber-expressions), such as `the loan is due on {string}`, and receives the values it matched.

```python
@then("the loan is due on {string}")
def _(due, library):
    assert library.loan("Dune").due == date.fromisoformat(due)
```

What a scenario starts from, such as an empty library or a test database, comes from the test runner's own **fixtures**: pytest's fixtures in Python, vitest's `test.extend` in TypeScript. A step receives the fixtures it names. A Feature's page ends with the fixtures its scenarios use, their doc comments and their code, so a reader learns what each scenario starts from beside the scenario itself.

## How scenarios run

Each package runs scenarios on its language's usual test runner, one test per scenario: pytest in Python, vitest or Jest in TypeScript. Every `.feature` file in a [tests folder](tests-folders.md) is collected and run; nothing has to register it.

- A step that no step definition matches fails.
- A step that two step definitions match fails, rather than one of them being chosen silently.
- *Given* and *Then* with the same text are different steps.

The same `.feature` files run unchanged in Python and in TypeScript, because both packages parse them with Cucumber's official Gherkin parser and match steps with Cucumber's official Cucumber Expressions library. Kanon itself proves this: its own behaviour is a single set of `.feature` files that both packages pass, each with its own step definitions.
