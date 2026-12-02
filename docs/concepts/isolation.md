# Isolation

A test that fails should point at its cause. Kanon holds each scenario to what its level allows, and fails a scenario that steps outside it, instead of letting it pass for the wrong reason.

## Unit scenarios replace other folders

A unit scenario runs its own folder's code for real. Code from any other folder is replaced by a test double: injected where the code takes it as an argument, patched where it does not (`monkeypatch` in pytest, `vi.mock` in vitest). Helpers inside the folder are never replaced: a unit scenario checks what goes into the folder's code and what comes out.

Kanon checks this while the tests run. It records which code each unit scenario executed, with per-test coverage (coverage.py contexts in Python, V8 coverage in Node), and fails a unit scenario that ran code from another folder, naming the files:

```text
UnitIsolationError: A unit scenario ran code from another folder: src/lending/fees/late.py. Replace it with a test double.
```

Code that runs when a module is first imported is not counted against any scenario.

**Why.** A unit scenario that runs other folders' code fails when those folders change, so its failures stop pointing at its own folder. Replacing the rest keeps each failure local, and makes the dependencies of a folder visible in its tests.

## Steps call only their own folder

At both levels, step definitions and fixtures call only code from their own folder. Types, interfaces and fixtures from elsewhere may be imported, and so may libraries. Kanon reads the imports of every step file before the tests run, and the check named `step-imports` fails on anything else:

```text
src/shop/__tests__/unit/cart_steps.py:1: step-imports: Steps call only code from their own folder (src/shop): shop.pricing is in src/shop/pricing.
```

**Why.** Steps reaching into other folders would make a folder's scenarios depend on code they don't describe. At an entry point, the rule makes scenarios black-box: they use only what the entry point offers.

## The network is blocked

Every test is blocked from opening a connection, except to the hosts the project runs itself, its **local hosts** (`localhost`, `127.0.0.1` and `::1` by default, set by `local_hosts` in [`kanon.toml`](../guides/configuration.md)). Unit scenarios may open no connection at all; integration scenarios may connect to the local hosts. Python blocks connections with pytest-socket; in TypeScript, Kanon's packages guard Node's sockets:

```text
ConnectionBlockedError: A test tried to connect to api.example.com:443 (allowed: localhost, 127.0.0.1, ::1).
```

A service the project does not run, such as a payment provider, is replaced by a fixture.

**Why.** A test that depends on someone else's system fails when that system is down, slow or changed, and passes or fails for reasons outside the project. There are no end-to-end tests against outside services in the repository: what the project owns is tested, and what it does not own is replaced.

## How the import graph is used

To check imports, Kanon builds an **import graph** of the project: which folder imports which, read from the source with Python and TypeScript parsers, never by running the code. The same graph gives each area of the documentation its "reaches" and "reached from" lines, so a reader sees how the parts depend on one another.
