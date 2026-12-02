---
status: accepted
date: 2026-12-02
---

# The decision records' folder is configurable

## Context and Problem Statement

Decision records lived in `docs/decisions/`, a fixed folder. Kanon's packages are separate repositories that implement the core's decisions: their scenarios are tagged with the core's records, which reach them in the core's submodule. Where does a project's `kanon check` look for the records its tags name?

## Considered Options

* Always `docs/decisions/`
* `docs/decisions/` by default, or the folder `kanon.toml` names

## Decision Outcome

Chosen option: "`docs/decisions/` by default, or the folder `kanon.toml` names", because several repositories can then share one set of records, the way adr-tools reads its folder from `.adr-dir`.

### Consequences

* Good, because a package checks its scenarios against the records of the project it implements.
* Bad, because a project can no longer assume where another project's records are.
