---
status: accepted
date: 2026-12-01
---

# Outgoing connections are blocked

## Context and Problem Statement

A test that reaches a service the project does not run fails when that service is down, slow or changed, and may act on it for real. Services the project runs in its own stack, such as its database, broker or mail server, are part of what integration scenarios should exercise. Which connections may a test open?

## Considered Options

* Allow every connection
* Block every connection
* Block outgoing, allow local

## Decision Outcome

Chosen option: "Block outgoing, allow local", because a test must not depend on a service the project does not run.

Every connection is blocked except to local hosts. A third-party service is replaced by a fixture. There are no end-to-end tests in the repository. Python uses pytest-socket; TypeScript uses a setup file.

### Consequences

* Good, because a run never depends on another company's service being up, and never sends it a real request.
* Bad, because the project's tests never exercise the real third-party service, so a change on its side shows up only outside them.
