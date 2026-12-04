---
status: accepted
date: 2026-12-03
---

# Each package tests what it offers, beside its entry points

## Context and Problem Statement

ADR-0011 split Kanon into a core repository and one repository per language, and kept one set of shared `.feature` files in the core that every package ran, from its `core/` submodule, as its own test suite. Each package's documentation then showed the core's scenarios and the core's decision records as if they were the package's, under a folder no user of the package knows, and its entry points had no scenarios of their own. Yet a package's users never see the core: they use the pytest plugin, the `kanon` command, the step keywords, the site plugin. Where should a package's scenarios live, and what becomes of the shared features?

## Considered Options

* The shared features in the core, run by every package from its submodule
* Each entry point names the core's features it runs, in `kanon.toml`
* Symbolic links from each entry point's tests folder to the core's features
* Each package's own scenarios, beside each of its entry points

## Decision Outcome

Chosen option: "Each package's own scenarios, beside each of its entry points", because tests sit next to what they test, and a package is tested through what it offers, as its users use it; the core is how the packages are built, which their users never see.

* The repositories stay as ADR-0011 split them: `kanon` holds the Rust crates and Kanon's decision records; `kanon-py` and `kanon-ts` each hold their binding and their packages, build the core from a `core/` submodule, and are released on their own.
* Every entry point of a package has its integration scenarios in its folder's `__tests__/integration/`: kanon-py's pytest plugin, step keywords, `kanon` command and MkDocs plugin; kanon-ts's `@kanon/vitest`, `@kanon/jest`, `@kanon/vitepress` and `kanon` command. They drive a sample project with what the package offers.
* Nothing in a package points to the core: its `kanon.toml` covers its own code, and its site shows only its own folders, scenarios and decision records.
* The core keeps no `.feature` files. It is tested with `cargo test`, and `scripts/compatibility.sh` runs each package's own scenarios against a change to the core before it is merged.
* A step may import a declared entry point: what a project exposes is there for anyone to use, so a functional scenario stays a black-box test (refines ADR-0003).
* A project without scenarios, such as the core, has nothing to tag its decisions with, so the check that every accepted decision is tagged applies to projects with scenarios (refines ADR-0007).

### Consequences

* Good, because each package's site opens with its entry points and the scenarios that show them, and documents nothing its users don't have.
* Good, because a scenario sits beside the code it tests, as the rest of Kanon asks of its users.
* Bad, because the two packages each keep their own copy of the scenarios they share, and nothing but review keeps those copies alike.
