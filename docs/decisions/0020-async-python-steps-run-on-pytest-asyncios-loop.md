---
status: accepted
date: 2026-12-04
---

# Async Python steps run on pytest-asyncio's loop

## Context and Problem Statement

pytest-bdd calls step functions synchronously: an `async def` step returns a coroutine that is never awaited, and its scenario fails. pytest-bdd has no support for async steps, and pytest-asyncio runs async tests and fixtures, not steps. Trying Kanon on an async library, every step had to run its coroutines on an event loop of its own, and a session kept in a context variable could not stay open from one step to the next. How should an `async def` step run?

## Considered Options

* No async steps: a step runs its coroutines itself
* Each scenario on an event loop of Kanon's own
* Each step on the event loop pytest-asyncio gives the test, keeping what it sets in context variables

## Decision Outcome

Chosen option: "Each step on the event loop pytest-asyncio gives the test", because pytest-asyncio is how a pytest project runs async code, and a step then shares the loop of the test's async fixtures, as an async test does.

* `kanon.given`, `kanon.when` and `kanon.then` accept an `async def` function. It runs on pytest-asyncio's runner for the test, in a copy of the test's context; what it sets in context variables is then set in the test's context until the test ends. pytest-asyncio does the same for its async fixtures.
* pytest-asyncio is a dependency of Kanon's Python package. A project that does not set `asyncio_default_fixture_loop_scope` gets no warning about it from Kanon's runs.

### Consequences

* Good, because async code is tested with async steps, without boilerplate, and a scope opened by one step lasts for the scenario.
* Bad, because pytest-asyncio has no public name for its runner: Kanon reaches it through pytest-asyncio's own fixture for it, which a new pytest-asyncio version could rename.
