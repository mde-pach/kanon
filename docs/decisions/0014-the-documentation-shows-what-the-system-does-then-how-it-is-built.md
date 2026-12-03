---
status: superseded by ADR-0015
date: 2026-12-02
---

# The documentation shows what the system does, then how it is built

## Context and Problem Statement

The generated documentation had one page per folder holding everything about it: every Feature with all its scenarios, the step definitions, the fixtures and the API. Every decision record was listed in the navigation. A reader who already knew the code could find their way; a reader discovering the system could not tell what it does without reading the folders one by one. How should the generated documentation be organised so that a newcomer can discover the system?

## Considered Options

* One page per folder holding its features, steps, fixtures and API
* A section for what the system does and one for how it is built, a page per Feature, and the test code apart
* Scenarios grouped by their tags as the main navigation

## Decision Outcome

Chosen option: "A section for what the system does and one for how it is built, a page per Feature, and the test code apart", because it separates the reader who wants to know what the system does from the one who works on its code, as living-documentation tools do (Serenity's Requirements and Test Results, Allure's Behaviors and Packages).

* **What it does**: each entry point, and its Features.
* **How it's built**: the areas, one per folder with code or scenarios, nested as the folders are, each opening with its README.
* A page per Feature: its rules, its scenarios, and how they are tested, built from the doc comments of the fixtures they use.
* **Code reference**: each folder's API, its step definitions, and a page per fixture.
* **Decisions**: one navigation entry, the index.
* **About these docs**: what the documentation is and where each part comes from, the same on every site.

### Consequences

* Good, because a newcomer reads what the system does before how it is built, and each listing gives a one-line summary taken from what the project already wrote.
* Good, because the test code no longer lengthens the pages that describe behaviour.
* Bad, because a Feature and the code it describes are on different pages, joined by links.
