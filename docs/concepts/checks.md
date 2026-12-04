# Checks and the baseline

Conventions written down as guidelines are learned slowly and broken quietly. Kanon checks its rules instead, and fails with an error when one is crossed. Each rule has a name, which every message starts with.

## Before the tests run

[`kanon check`](../guides/command.md#kanon-check) reads the project without running it:

- `tests-folder-content`: a [tests folder](tests-folders.md) holds only `.feature` files, step definitions and fixtures;
- `scenario-level`: a `.feature` file sits in `unit/` or `integration/`;
- `entry-point-missing`: a declared [entry point](entry-points.md) exists;
- `testpaths`: the test runner's own settings, such as pytest's `testpaths`, leave out no tests folder, so a plain run runs every scenario;
- `step-imports`: [steps call only their own folder](isolation.md#steps-call-only-their-own-folder);
- `decision-record`, `untagged-decision`, `unknown-decision-tag`, `superseded-decision-tag`, `decision-in-code`: [decision records](decisions.md) are well formed and held by scenarios;
- `doc-comment`: [doc comments](doc-comments.md) match their code;
- `broken-link`: links in READMEs and documents lead somewhere;
- `gherkin-syntax`, `syntax-error`: the files Kanon reads can be parsed.

It prints one line per violation, with the file, the line, the rule and what is wrong, then a count, and exits with 1:

```text
src/shop/__tests__/unit/cart_steps.py:1: step-imports: Steps call only code from their own folder (src/shop): shop.pricing is in src/shop/pricing.
Found 1 violation.
```

## While the tests run

The test runner, through Kanon's package, fails a scenario that:

- [runs another folder's code](isolation.md#unit-scenarios-replace-other-folders) in a unit scenario;
- [opens a blocked connection](isolation.md#the-network-is-blocked);
- has a step no step definition matches, or one that two match.

## Adopting Kanon in an existing project

An existing project rarely passes every check on day one. [`kanon baseline`](../guides/command.md#kanon-baseline) records today's violations in `.kanon-baseline.json`, by rule and by file rather than by line, so ordinary edits keep it valid. From then on, `kanon check` fails only on violations that are not in the baseline.

The baseline only shrinks: when a recorded violation is fixed, its entry is removed, and running `kanon baseline` again never adds one. The project improves one file at a time, and no new violation gets in. PHPStan's baseline works the same way.
