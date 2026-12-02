# 0008 One repository with a Rust core and a wrapper per language

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

Kanon supports Python and TypeScript projects. Much of its work reads the project without running it: configuration, folders and test levels, the import graph, decision records and tags, links, diagnostics and the generated pages. The rest must run inside each language's test runner. How should Kanon itself be built?

## Considered Options

* A separate implementation in each language
* One Rust core with Python and TypeScript wrappers

## Decision Outcome

Chosen option: "One Rust core with Python and TypeScript wrappers", because anything that reads the project without running it is then written once.

The repository is one Cargo workspace with a virtual manifest:

* `crates/` holds the Rust crates in a flat folder, with a shared prefix and underscores: `kanon` (the command), `kanon_configuration`, `kanon_imports`, `kanon_decisions`, `kanon_gherkin`, `kanon_pages` and `kanon_diagnostics`. Ruff, uv, Biome and Oxc are laid out the same way.
* `bindings/python` (PyO3 and maturin) and `bindings/node` (napi-rs) connect the core to each language, as in Hugging Face tokenizers.
* `packages/vitest` and `packages/jest` hold the plain TypeScript runner packages, as `packages/` does in Rolldown and Biome.
* `compatibility/features/` holds the shared `.feature` files every wrapper must pass, after Cucumber's Compatibility Kit.

The pytest plugin, the vitest and Jest integration, block network and per-test coverage stay in the host languages, because they hook into the test runner while tests run.

### Consequences

* Good, because the rules, their messages and the pages are the same for Python and TypeScript projects.
* Bad, because every release builds native packages for each platform.
* Bad, because working on Kanon needs Rust as well as Python and TypeScript.

## Scenarios tagged @adr-0008 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [One core checks Python and TypeScript alike](../../compatibility/features/index.md#one-core-checks-python-and-typescript-alike)

