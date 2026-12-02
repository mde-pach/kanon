# Packages

The core does the checks and arranges the pages. A package connects it to a language's test
runner and documentation tool, and has its own documentation:

- [Kanon for Python](https://mde-pach.github.io/kanon-py/): `kanon` on PyPI, with the `kanon`
  command, the pytest plugin, and an MkDocs plugin for Material for MkDocs.
- [Kanon for TypeScript](https://mde-pach.github.io/kanon-ts/): `@kanon/vitest`,
  `@kanon/jest`, `@kanon/vitepress`, and `@kanon/core` with the `kanon` command.

Both packages pass the same scenarios, the [shared features](https://github.com/mde-pach/kanon/tree/main/compatibility/features),
each with its own step definitions; only the doc comment checks are each language's own.

## A project in both languages

A project with a Python backend and a TypeScript frontend keeps one `kanon.toml`. Each runner
saves its run's report, and [`kanon pages`](command.md#kanon-pages) joins them into one site.
Either package's `kanon` command does it: both run the same core.

```sh
pytest --kanon-report .kanon/python.json
KANON_REPORT=.kanon/typescript.json vitest run
kanon pages python=.kanon/python.json typescript=.kanon/typescript.json
mkdocs build          # or: vitepress build, with @kanon/vitepress
```
