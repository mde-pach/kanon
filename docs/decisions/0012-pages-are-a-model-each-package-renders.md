---
status: accepted
date: 2026-12-02
---

# Pages are a model each package renders

## Context and Problem Statement

The core arranged the pages and also wrote them as Markdown for MkDocs Material, the first documentation tool. A Python project documents itself with MkDocs, but a TypeScript project uses its own tools, and the core cannot carry every tool's syntax. Where is a site's look decided?

## Considered Options

* The core writes Markdown for MkDocs, and other tools adapt to it
* The core writes a model of the site, and each package renders it with its language's tools

## Decision Outcome

Chosen option: "The core writes a model of the site, and each package renders it with its language's tools", because a site should be built with the tools of the project's own language, and only the arrangement is shared.

* After a passing run, the core writes `pages.json`: pages of typed blocks, inline text with typed links, and the navigation. It names no documentation tool.
* `kanon` (Python) renders it with an MkDocs plugin for Material for MkDocs, and mkdocstrings for the API.
* `@kanon/vitepress` renders it for VitePress, with TypeDoc for the API.
* `kanon pages` joins the reports of several runs, for a project whose scenarios run in more than one runner.

### Consequences

* Good, because each language gets a site built with its usual tools, and the same arrangement.
* Good, because a new documentation tool needs a renderer, not a change to the core.
* Bad, because each renderer is written once per tool, and must follow the model's format.
