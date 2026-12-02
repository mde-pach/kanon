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

The shared features in `compatibility/features/` are Kanon's behaviour. Each package runs them
with its own step definitions, and must pass them all. A change to Kanon's behaviour starts
there: change a scenario, change the core, then move each package's pin to the new commit:

```sh
git submodule update --remote core   # in kanon-py and in kanon-ts
git add core
```

## Decisions

Decision records are in `docs/decisions/`, in [MADR](https://adr.github.io/madr/). Only accepted decisions are
recorded. A record is never edited after it is recorded, except to mark it superseded by a
newer one, and every record not superseded is tagged by at least one scenario.

## Checking against both packages

`scripts/compatibility.sh` clones kanon-py and kanon-ts into `target/kanon-packages/`, puts
this checkout in their `core/`, runs the shared features through both, then Kanon's checks on
the core. It needs Rust, uv, Node and Bun. CI runs it on every change, so a change to the core
is checked against both packages before it is merged.

## The site

This site is the README, the guides and the decision records, as written. Kanon generates the
packages' sites, not this one.

```sh
bun install
bun run docs:dev      # or docs:build, into .vitepress/dist/
```
