---
status: accepted
date: 2026-12-01
---

# Unit scenarios replace other folders

## Context and Problem Statement

A unit scenario checks the code of one folder: the files directly in it, not its subfolders. If the code it uses from other folders also runs for real, a failure can come from anywhere in the project. What should a unit scenario do with code from other folders?

## Considered Options

* Use other folders' real code (Fowler's sociable unit tests)
* Replace every other folder

## Decision Outcome

Chosen option: "Replace every other folder", because a failing unit scenario then points at its own folder.

Code in the folder runs for real, and helpers inside it are never mocked. Code from any other folder is replaced by a test double: injected where the code allows it, patched where it does not. Kanon records which code each unit scenario runs, and fails a scenario that ran another folder's code. Integration scenarios are where folders run together.

### Consequences

* Good, because a failing unit scenario names the folder at fault.
* Bad, because recording the code each scenario runs makes unit runs slower.
* Bad, because code that runs at import time is not attributed to any test, so it escapes the check.
