# Packages

The core does the checks and arranges the pages. A package connects it to a language's test
runner and documentation tool. Each package has its own documentation.

## Python

[Kanon for Python](https://mde-pach.github.io/kanon-py/): the `kanon` command, the pytest
plugin, and an MkDocs plugin for Material for MkDocs.

## TypeScript

[Kanon for TypeScript](https://mde-pach.github.io/kanon-ts/): `@kanon/vitest` for vitest,
`@kanon/jest` for Jest, `@kanon/vitepress` for VitePress, and `@kanon/core`, the `kanon` command.

## A project in both

A project with a Python backend and a TypeScript frontend uses both packages on one
`kanon.toml`. Each runner saves its run's report, and `kanon pages` joins them into one site:

```sh
pytest --kanon-report .kanon/python.json
KANON_REPORT=.kanon/typescript.json vitest run
kanon pages .kanon/python.json .kanon/typescript.json
```
