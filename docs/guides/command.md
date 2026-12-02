# The kanon command

Both packages install the same `kanon` command: `kanon` on PyPI, `@kanon/core` on npm. It runs
from anywhere inside a project with a `kanon.toml`.

## kanon check

Runs every check that needs no test run: the tests folders, the imports of steps, the decision
records and their tags, links in READMEs and documents, and doc comments. It prints one line per
violation, then a count:

```text
src/shop/__tests__/unit/cart_steps.py:1: step-imports: Steps call only code from their own folder (src/shop): shop.pricing is in src/shop/pricing.
Found 1 violation.
```

Each line gives the file, the line when there is one, the rule and what is wrong. Violations
recorded in the baseline are not printed.

## kanon baseline

Records today's violations in `.kanon-baseline.json`, by rule and file, so that `kanon check`
fails only on new ones. Run again, it can only shrink the baseline; `kanon check` also removes
the entries of violations that are gone.

## kanon pages

Writes the documentation model, `pages.json`, from the reports of several test runs, for a
project whose scenarios run in more than one runner. Every run must have passed.

```sh
kanon pages python=.kanon/python.json typescript=.kanon/typescript.json
```

`NAME=REPORT` shows that run's step definitions and fixtures under `NAME`; a bare `REPORT` shows
them as they are. `--strip PREFIX` removes a prefix from the file paths in the reports, for runs
made in a project that holds this one in a subfolder.

## Exit codes

- `0`: nothing found, or the command did what it was asked.
- `1`: `kanon check` found violations.
- `2`: an error, such as no `kanon.toml`, an unknown setting or a report that cannot be read.

`kanon --help` and `kanon <command> --help` describe the options; `kanon --version` prints the
version.
