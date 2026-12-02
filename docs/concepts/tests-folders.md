# Tests folders and levels

Scenarios live beside the code they describe. Each folder of code keeps its scenarios, step definitions and fixtures in a `__tests__` folder next to it, split into two subfolders, `unit/` and `integration/`, which set the **level** of the scenarios inside.

```text
src/lending/loans/
├── borrowing.py
├── returning.py
└── __tests__/
    ├── conftest.py              fixtures and steps shared by both levels
    ├── unit/
    │   ├── borrowing.feature
    │   └── steps.py
    └── integration/
        └── storage.feature
```

## Why beside the code

Documentation kept in one place and code in another drift apart. A scenario kept next to its code is found when the code is read, reviewed when the code changes, and moved when the code moves. A scenario can't quietly outlive the code it describes.

## What a folder is

Kanon's unit of code is a **folder**: the files directly in it. Its subfolders are other folders, each with their own scenarios. A folder is what a [unit scenario](isolation.md) checks on its own, what the [documentation](documentation.md) shows as an area, and what the [import rules](isolation.md#steps-call-only-their-own-folder) are about.

## The two levels

- A **unit** scenario checks one folder on its own. Code from any other folder is replaced by a test double, and no network connection is opened. When it fails, the cause is in that folder.
- An **integration** scenario checks the folder with the real code around it, and may connect to the services the project runs itself, such as its database. When it fails, the cause is in how the parts fit together.

Scenarios at an [entry point](entry-points.md) are integration scenarios that use the system the way its users do.

Both levels run the same way, on the same runner. The only difference is what is real around the folder: [isolation](isolation.md) explains how Kanon holds unit scenarios to it.

## What a tests folder may hold

- `.feature` files, only in `unit/` or `integration/`, since the subfolder sets their level;
- step definitions and fixtures, in a level's subfolder when only that level uses them, or directly in `__tests__/` when both do.

Nothing else: no other subfolder, no README, and no tests folder inside another. The checks named `tests-folder-content` and `scenario-level` fail on anything else, so the layout stays the same in every folder of every project.
