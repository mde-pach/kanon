# 0009 Kanon is published as kanon on PyPI and under @kanon on npm

Accepted · 2026-12-01
{: .kanon-meta }

## Context and Problem Statement

Python projects install Kanon from PyPI and need both the `kanon` command and a pytest plugin. TypeScript projects install it from npm and need the native core and an integration for their test runner, vitest or Jest. Under which names is Kanon published?

## Considered Options

* A separate pytest plugin package and unscoped npm names
* One `kanon` distribution and an `@kanon` scope

## Decision Outcome

Chosen option: "One `kanon` distribution and an `@kanon` scope", because the command and the pytest plugin ship together as Tach does, and an npm scope groups related packages as `@swc`, `@biomejs` and `@vitest` do.

* On PyPI, `kanon` holds the `kanon` command and the pytest plugin, registered through the `pytest11` entry point.
* On npm, `@kanon/core` is the native core, and `@kanon/vitest` and `@kanon/jest` are the runner packages.

### Consequences

* Good, because a Python project installs one package.
* Good, because a TypeScript project installs one runner package, which brings in the core.
* Bad, because the names must be checked as free on both registries before anything is published.

## Scenarios tagged @adr-0009 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [The kanon command comes with the package](../../compatibility/features/index.md#the-kanon-command-comes-with-the-package)

