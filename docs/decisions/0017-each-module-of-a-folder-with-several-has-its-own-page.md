---
status: accepted
date: 2026-12-03
---

# Each module of a folder with several has its own page

## Context and Problem Statement

ADR-0015 documents a folder's code on the folder's page and leaves private modules out. On kanon-py, whose shared code is a set of private modules in the package folder (`_collection.py`, `_report.py`, …), the Internals section was empty while the entry points looked like the whole system, and the package folder itself sat in Internals as the only item, although it holds the entry points. A module is a unit of code as a folder is. How should the modules of a folder show?

## Considered Options

* Every module on its folder's page, as ADR-0015 has it
* A folder of its own for every internal part
* A page for each module of a folder that holds several

## Decision Outcome

Chosen option: "A page for each module of a folder that holds several", because a module is a unit of code as a folder is, and the code stays where its authors put it, as mkdocstrings, TypeDoc and rustdoc give each module its own page.

* A folder holding several modules lists them under **Modules**, each with the first sentence of its doc comment (its docstring in Python, its `@packageDocumentation` comment in TypeScript). Each module's page shows its file, its doc comment, then its **Code**. The package's own module (`__init__.py`, `index.ts`) stays on the folder's page.
* Private modules are documented: Internals is where a project's private code is shown. Files that run a package, such as `__main__.py`, are left out, and so are the scripts a Python package ships as assets.
* A package folder holding the entry points opens Internals with its README, as a folder with subfolders does, instead of being an item in it.

### Consequences

* Good, because a package's internal parts show in Internals without moving its code.
* Bad, because a folder of many small modules has many short pages.
