# The generated documentation

Kanon builds a project's documentation from what the rest of the framework keeps true: the scenarios, the fixtures' and the code's doc comments, the READMEs and the decision records. It builds it only after a run in which every scenario passed, so it can never show behaviour the system doesn't have.

## What it contains

A reader discovering a system wants to know what it does before how it is built; someone working on it wants the code, and the test code beside the behaviour it checks. The documentation follows the source folders once, in this order:

- **Home**: the project's README.
- **Guides**: the project's own documents, included as written, in the order `kanon.toml` lists them. `docs/index.md`, when the project has one, opens the section. Below the folder the documents share, each folder of documents is a sub-section named after it.
- **Entry points**: the [entry points](entry-points.md), the parts people or other programs use, each with its first sentence.
- **Internals**: the other folders with code or scenarios, what the entry points are built from, nested as they are on disk, each with its first sentence. A single folder holding all the others, such as the project's package, opens this section with its README.
- **A folder's page**: its path and the folders it uses, its README, its Features with their first sentence, then its **Code**.
- **A Feature's page**: its file and decisions, its rule (the Feature's description), then its scenarios. The page ends with the fixtures its scenarios use and the support code they call.
- **Decisions**: the decision records, each with the scenarios that show it.
- **About these docs**: how to read the site and where each part comes from.

Every page ends with the day it was generated, the commit, and the file it comes from.

## Steps, fixtures and support code

Each step of a scenario is one line. Opening it shows the step definition that ran it: its doc comment, its code, and its file and line. The end of the Feature's page shows each **fixture** its scenarios use, with its doc comment and code, then the **support code** the steps and fixtures call, from their files: each with its doc comment, then its code. A class shows the methods the page's code calls, and those they call in turn; a comment marks where others are left out. A class whose methods the page never calls, such as a test double the code under test uses, is shown whole.

In the signature of shown code, names lead where they are defined: a fixture or support code to the end of the page, a value an earlier step of the scenario returned (pytest-bdd's `target_fixture`) to that step, and Kanon's own names, such as `given` or `Given`, to their documentation.

## Code

A folder's Code section documents its code as the language's reference tools do: mkdocstrings for Python, TypeDoc for TypeScript. Each name opens with its signature, its types linked to their definitions; under it, a **Definition** tab with its description, parameters, value returned and exceptions, and a **Source** tab with its code, file and line. A name folds on its signature, and a class's members start folded. What is marked `@internal` in TypeScript is left out.

A folder that holds several modules lists them under **Modules**, each with the first sentence of its doc comment, and each module has its own page: its file, its doc comment, then its Code. The package's own module, `__init__.py` or `index.ts`, stays on the folder's page.

## How it is built

The documentation is built in two steps, so that each language renders it with its own tools:

1. After a passing run, Kanon's core arranges every page as a **model**, `pages.json`: pages made of headings, lists, steps and links, with a navigation tree. The model names no documentation tool.
2. Each package renders the model with its language's documentation tool: Material for MkDocs in Python, VitePress in TypeScript.

A failing run writes no model, so no site is built from it. A project whose scenarios run in both languages joins the runs' reports with [`kanon pages`](../guides/command.md#kanon-pages) into one model.
