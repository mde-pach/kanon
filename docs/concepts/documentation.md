# The generated documentation

Kanon builds a project's documentation from what the rest of the framework keeps true: the scenarios, the fixtures' and the code's doc comments, the READMEs and the decision records. It builds it only after a run in which every scenario passed, so it can never show behaviour the system doesn't have.

## What it contains

A reader discovering a system wants to know what it does before how it is built; someone working on it wants the code. The documentation is arranged for both, in this order:

- **Home**: the project's README, then a card for each entry point and each top-level area, with its first sentence.
- **Guides**: the project's own documents, included as written.
- **What it does**: each [entry point](entry-points.md), with its Features.
- **How it's built**: the **areas**, nested as the folders are. An area is a folder with code or scenarios, or a folder whose README describes the areas below it. Each opens with its README, lists its Features, and says how they are tested.
- A page per **Feature**: its rules (the Feature's description), its scenarios as a list, how they are tested, then the scenarios themselves, each step linked to its step definition.
- **Code reference**: each folder's API, rendered from its doc comments; its step definitions; a page per fixture.
- **Decisions**: the decision records, each with the scenarios that show it.
- **About these docs**: what the documentation is and where each part comes from, the same on every site.

Every page ends with the day it was generated, the commit, and the file it comes from.

## How it's tested

Each Feature says, in plain words, how its scenarios are tested. Kanon writes a fixed sentence for the kind of scenario (a folder's code on its own, a folder with the code it reaches, or an entry point used from outside), then lists each fixture the steps use, with the first sentence of its doc comment and what it is built from:

> These scenarios run the Loans code on its own; code from other folders is replaced. They start from:
>
> - `library`: An empty library: no books, no members.
>     - `database`: A SQLite database with the schema applied.
> - `today`: The day the scenario runs: 2 December 2026.

Every sentence comes from the project; Kanon adds only the fixed sentence. Each fixture links to its own page, with its whole doc comment, how long it lives, where it is defined and what uses it.

## Code reference

The code reference documents each folder's API with the language's documentation tool: mkdocstrings for Python, TypeDoc for TypeScript. Private modules (a leading `_` in Python) and what is marked `@internal` in TypeScript are left out.

## How it is built

The documentation is built in two steps, so that each language renders it with its own tools:

1. After a passing run, Kanon's core arranges every page as a **model**, `pages.json`: pages made of headings, lists, steps and links, with a navigation tree. The model names no documentation tool.
2. Each package renders the model with its language's documentation tool: Material for MkDocs in Python, VitePress in TypeScript.

A failing run writes no model, so no site is built from it. A project whose scenarios run in both languages joins the runs' reports with [`kanon pages`](../guides/command.md#kanon-pages) into one model.
