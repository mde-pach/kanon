# Contributing

Kanon is three repositories: this core, [kanon-py](https://github.com/mde-pach/kanon-py) and
[kanon-ts](https://github.com/mde-pach/kanon-ts). The [repositories and names](https://github.com/mde-pach/kanon/blob/main/docs/repository-layout.md)
page, in the repository, explains what goes where.

## The core

```sh
git clone https://github.com/mde-pach/kanon
cd kanon
cargo test
cargo clippy --all-targets -- -D warnings
```

Each package tests what it offers with its own scenarios, beside its entry points: what users of
the core see is the packages. A change to Kanon's behaviour changes those scenarios and the core,
then moves each package's pin to the new commit:

```sh
git submodule update --remote core   # in kanon-py and in kanon-ts
git add core
```

## Decisions

Decision records are in `docs/decisions/`, in [MADR](https://adr.github.io/madr/). Only accepted decisions are
recorded. A record is never edited after it is recorded, except to mark it superseded by a
newer one. The core has no scenarios of its own, so its records are not tagged by any.

## Checking against both packages

`scripts/compatibility.sh` clones kanon-py and kanon-ts into `target/kanon-packages/`, each at
its branch of the same name as this one when it has one, at `main` otherwise. It puts this
checkout in their `core/`, runs each package's own scenarios, then Kanon's checks on the
core. It needs Rust, uv, Node and Bun. CI runs it on every change, so a change to the core
is checked against both packages before it is merged. A change that needs the packages to
change too is pushed on a branch of the same name in each.

## The site

This site is the README, the guides and the decision records, as written. Kanon generates the
packages' sites, not this one.

```sh
bun install
bun run docs:dev      # or docs:build, into .vitepress/dist/
```
