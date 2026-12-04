---
status: accepted
date: 2026-12-03
---

# The documentation follows the source folders and shows test code where it is used

## Context and Problem Statement

ADR-0014 split the generated documentation into What it does, How it's built and a Code reference, with the step definitions and a page per fixture in the Code reference. Readers working through real tasks, on a sample library project and on kanon-py, found the same folders listed in several sections, step definitions far from the steps they run, and fixtures on pages of their own that nothing in a scenario led to. How should the pages be organised, and where should the test code and the code reference sit, so that the documentation reads naturally?

## Considered Options

* The sections of ADR-0014, with the test code in the Code reference
* The source folders listed in each of What it does, How it's built, How it's tested and Code reference
* One tree that follows the source folders, the code on each folder's page, and the step definitions and fixtures on one page per tests folder
* One tree that follows the source folders, the code on each folder's page, and the step definitions and fixtures on the Feature page that uses them
* "Run by" under each function: the Features whose scenarios ran it, from the run's coverage

## Decision Outcome

Chosen option: "One tree that follows the source folders, the code on each folder's page, and the step definitions and fixtures on the Feature page that uses them", because a reader finds each thing where they need it: the step definition under the step it runs, the fixture at the end of the page whose scenarios start from it, and a folder's code on that folder's page, as Serenity shows a step's implementation and as pytest and Cucumber list fixtures and step usage.

* **Entry points**: the parts people or other programs use, as Kanon's configuration names them. **Internals**: the other folders, nested as on disk, as Django's documentation separates its internals. Each has an index page listing its folders with the first sentence of their README.
* **A folder's page**: its path and the folders it uses, its README, its Features with their first sentence, then its **Code**.
* **A Feature's page**: its file and decisions, its rule, then its scenarios. Each step is one line that opens on the step definition that ran it. The page ends with the **Fixtures** its scenarios use, then the **Support code** its steps and fixtures call.
* **In shown code**, the names in a function's first line lead where they are defined: a fixture or support code to the end of the page, a value an earlier step of the scenario returned (pytest-bdd's `target_fixture`) to that step, and Kanon's own names to their documentation.
* **The Code section** shows each name as the language's reference tools do (rustdoc, Sphinx, mkdocstrings): its signature heads it, with its types linked; under it, a Definition tab with its description, parameters, returns and exceptions, and a Source tab with its code, file and line. A name folds on its signature, and a class's members start folded.
* **Decisions** lists every record in the navigation, each with the scenarios that show it. **Guides** are at `/guides/`.
* "Run by" was left out: running the tests says which scenarios check a function, and the lists repeated the same Features under every helper.

### Consequences

* Good, because each folder appears once in the navigation.
* Good, because a step, its definition, and the fixtures it starts from are on one page, as a reader follows them.
* Bad, because a fixture used by several Features is shown on each of their pages.
* Bad, because the step definitions of a folder are no longer listed together: a reader looking for a step to reuse reads the Features of that folder.
