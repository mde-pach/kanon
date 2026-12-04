---
status: superseded by ADR-0016
date: 2026-12-02
---

# A core repository and one repository per language

## Context and Problem Statement

Kanon has a Rust core and two wrappers, one for Python and one for TypeScript. In one repository, every change brought Rust, Python and Node tooling together, and the Python and TypeScript packages are projects of their own: each has its users, its releases and its documentation. How should Kanon's code be split into repositories?

## Considered Options

* One repository with a Rust core and a wrapper per language
* A core repository and one repository per language

## Decision Outcome

Chosen option: "A core repository and one repository per language", because each wrapper is a project of its own, with one toolchain, its own releases and its own documentation.

* `kanon` holds the Rust crates (`kanon`, `kanon_configuration`, `kanon_imports`, `kanon_decisions`, `kanon_gherkin`, `kanon_pages`, `kanon_diagnostics`), the shared `.feature` files every wrapper must pass, and Kanon's decision records.
* `kanon-py` holds the PyO3 binding and the pytest plugin, published as `kanon` on PyPI.
* `kanon-ts` holds the napi-rs binding and the runner packages, published as `@kanon/core`, `@kanon/vitest` and `@kanon/jest`.
* Each wrapper pins the core as a Git submodule at `core/`. It builds the core's crates from there and runs the shared features from there, so one pin fixes both. tree-sitter keeps its Python and Node bindings in their own repositories the same way, and Cucumber's implementations each run the Compatibility Kit at a pinned version.

### Consequences

* Good, because each repository needs one toolchain, and its continuous integration only that.
* Good, because each package is released on its own.
* Bad, because a change to the core reaches a wrapper only when the wrapper moves its pin, so a change across languages takes several pull requests.
