# A project in both languages

A project with a Python backend and a TypeScript frontend keeps one `kanon.toml`, and runs its
scenarios with both packages. Each runner saves its run's report, and
[`kanon pages`](command.md#kanon-pages) joins them into one site. Either package's `kanon`
command does it: both run the same core.

```sh
pytest --kanon-report .kanon/python.json
KANON_REPORT=.kanon/typescript.json vitest run
kanon pages python=.kanon/python.json typescript=.kanon/typescript.json
mkdocs build          # or: vitepress build, with @kanon/vitepress
```

`python=` and `typescript=` name each run: its step definitions and fixtures are shown under
that name, so two runs' fixtures of the same name stay apart. The site is built only when both
runs passed.
