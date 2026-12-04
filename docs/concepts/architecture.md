# How Kanon is built

Kanon is one core and a package per language, each in its own repository.

```text
   kanon-py (Python)               kanon-ts (TypeScript)
   pytest, MkDocs                  vitest, Jest, VitePress
          │                                 │
          └──────── Cucumber Messages ──────┘
                    and run reports
                           │
                           ▼
              kanon: the Rust core (this site)
   reads the project, checks it, arranges the pages
```

## The core: everything that reads the project

The core is written once, in Rust, and does all the work that reads the project without running it:

- finding the project and reading `kanon.toml`;
- the [folder layout and the levels](tests-folders.md);
- the [import graph](isolation.md#how-the-import-graph-is-used) of Python and TypeScript code, with Python's and TypeScript's own parsers (Ruff's and Oxc's);
- [decision records](decisions.md), their tags and [links](doc-comments.md#links-stay-valid);
- the [checks](checks.md) and the baseline;
- arranging the [documentation](documentation.md) as a model.

It runs as the `kanon` command, and as a library inside each package. It offers no API of its own: projects use it through their language's package.

**Why one core.** The rules must mean exactly the same in every language. Written twice, they would drift apart; written once, a Python project and a TypeScript project are checked by the same code.

## The packages: everything that runs inside a test runner

What has to happen while the tests run belongs to each language, inside its test runner:

- **[kanon-py](https://mde-pach.github.io/kanon-py/)**: a pytest plugin that collects `.feature` files and runs them with pytest-bdd, blocks the network with pytest-socket, checks isolation with per-test coverage, and reports the run; the MkDocs plugin that renders the documentation; the `kanon` command, calling the core through PyO3.
- **[kanon-ts](https://mde-pach.github.io/kanon-ts/)**: `@kanon/vitest` and `@kanon/jest`, which turn scenarios into native tests and pass them the runner's fixtures; `@kanon/vitepress`, which renders the documentation; `@kanon/core`, the `kanon` command and the binding to the core through napi-rs.

## Gherkin is parsed by Cucumber's own parsers

Each package parses `.feature` files with Cucumber's official Gherkin parser for its language, and hands the result to the core as **Cucumber Messages**, Cucumber's standard format for scenarios and their results. The core never parses Gherkin itself. Every language reads scenarios exactly as Cucumber does, and the core reads one format for all of them.

## The run report and the page model

After a run, a package sends the core a **run report**: the Cucumber Messages of the run (scenarios, steps, results, step definitions) and what the runner knows of steps and fixtures (their doc comments, the fixtures they use). From a passing run, the core writes the **page model**, `pages.json`, which each package renders with its own documentation tool.

## Each package tested as it is used

Each package tests what it offers, the way its users use it: every entry point, such as the pytest plugin or `@kanon/vitest`, has its scenarios beside it, which drive a sample project. The core is how the packages are built, and it is tested with Rust's own tests. A change to the core reaches each package when the package moves its copy of the core, a Git submodule, to the new commit, and every change to the core is run against both packages' scenarios before it is merged.

## Published names

`kanon` on PyPI (the command, the pytest plugin and the MkDocs plugin), and `@kanon/core`, `@kanon/vitest`, `@kanon/jest` and `@kanon/vitepress` on npm. Nothing is released yet.
