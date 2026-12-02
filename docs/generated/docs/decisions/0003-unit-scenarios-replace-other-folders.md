# 0003 Unit scenarios replace other folders

Accepted · 2026-12-01
{: .kanon-meta }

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

## Scenarios tagged @adr-0003 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [Python steps import their own folder, types and libraries](../../compatibility/features/index.md#python-steps-import-their-own-folder-types-and-libraries)
- [A Python step importing another folder fails](../../compatibility/features/index.md#a-python-step-importing-another-folder-fails)
- [TypeScript steps may import types from another folder, not values](../../compatibility/features/index.md#typescript-steps-may-import-types-from-another-folder-not-values)
- [A unit scenario that runs another folder's code fails](../../compatibility/features/index.md#a-unit-scenario-that-runs-another-folder-s-code-fails)
- [A unit scenario that replaces the other folder passes](../../compatibility/features/index.md#a-unit-scenario-that-replaces-the-other-folder-passes)
- [An integration scenario runs other folders for real](../../compatibility/features/index.md#an-integration-scenario-runs-other-folders-for-real)

