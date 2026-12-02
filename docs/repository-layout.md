# Kanon's repositories and names

Kanon is a core and one repository per language ([ADR-0011](https://github.com/mde-pach/kanon/blob/main/docs/decisions/0011-a-core-repository-and-one-repository-per-language.md)):

- [kanon](https://github.com/mde-pach/kanon), the core: the Rust crates, the shared `.feature` files every package must pass, and Kanon's decision records.
- [kanon-py](https://github.com/mde-pach/kanon-py): the Python package, published as `kanon`.
- [kanon-ts](https://github.com/mde-pach/kanon-ts): the TypeScript packages, published under `@kanon` ([ADR-0009](https://github.com/mde-pach/kanon/blob/main/docs/decisions/0009-kanon-is-published-as-kanon-on-pypi-and-under-kanon-on-npm.md)).

Each package pins the core as a Git submodule at `core/`. What belongs where follows one rule: what only reads the project goes in the core; what hooks into a test runner or a documentation tool while it runs stays in the language's package.

This page holds the conventions for naming new parts, and where they come from. It lists no files: the repositories themselves show what they hold.

## Naming conventions

- **Crates sit in one flat `crates/` folder and share the `kanon_` prefix**, with underscores. The command's crate is `crates/kanon`.
    - Ruff (`ruff_linter`, `ruff_diagnostics`, `ruff_workspace`, with the CLI in `crates/ruff`), uv (`crates/uv`), Biome (`biome_cli`, `biome_configuration`) and Oxc (`oxc_parser`, `oxc_diagnostics`) do the same.
    - matklad's "Large Rust Workspaces" and Microsoft's Pragmatic Rust Guidelines (M-CRATES-FLAT-FOLDER) recommend one workspace with every crate in one direct subfolder, relationships shown by prefixes rather than nesting.
    - RFC 940 makes Cargo turn `-` into `_` for the crate name, so an underscore name is the same string in `Cargo.toml` and in `use` statements. Biome, Oxc, swc, Rolldown and Ruff use underscores.
- **npm packages sit in `packages/`, each folder named after the unscoped part of the package name**, as in Rolldown and Biome.
- **A part's name says what it does, in the words its field uses.**
    - Errors and messages are "diagnostics", as in `oxc_diagnostics`, `biome_diagnostics` and `ruff_diagnostics`.
    - The configuration is "configuration", as in `biome_configuration` and uv's `uv-configuration`. "Workspace" is avoided, because Cargo and uv already use it for something else.
    - The data structure of imports is the "import graph", Grimp's word; import-linter checks it against rules.
    - Decision records use MADR's words, MADR now standing for "Markdown Any Decision Records". The tag stays `@adr-NNNN`, matching MADR's `superseded by ADR-NNNN`.
    - The types that receive Cucumber Messages are named after Cucumber's own project, Gherkin.
    - The documentation model is "pages": the core arranges pages, and each package renders them.
- **The shared `.feature` files sit in `compatibility/features/`.** Cucumber's Compatibility Kit is the set of acceptance tests every Cucumber implementation must pass, and cucumber-js runs it from `compatibility/features`. A bare `features/` is Cucumber's default folder for a project's own specifications, which would contradict Kanon's `__tests__/` rule.

## Wording

- The part that stops tests from opening outgoing connections is called **block network**, after pytest-recording's `--block-network` option. pytest-socket says `--disable-socket`, and nock `disableNetConnect()`.
- Finding scenarios and assigning their levels is called **collection**, as in pytest.

## Sources

- [RFC 940: hyphens considered harmful](https://rust-lang.github.io/rfcs/0940-hyphens-considered-harmful.html)
- [uv crates](https://github.com/astral-sh/uv/tree/main/crates), [Oxc](https://github.com/oxc-project/oxc), [Rolldown](https://github.com/rolldown/rolldown), [swc](https://github.com/swc-project/swc), [Ruff](https://github.com/astral-sh/ruff), [Biome](https://github.com/biomejs/biome)
- [matklad: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html), [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)
- [import-linter contract types](https://import-linter.readthedocs.io/en/stable/contract_types/), [Grimp](https://grimp.readthedocs.io/)
- [Cucumber Compatibility Kit](https://github.com/cucumber/compatibility-kit), [cucumber-js compatibility spec](https://github.com/cucumber/cucumber-js/blob/main/compatibility/cck_spec.ts)
- [pytest-recording](https://pypi.org/project/pytest-recording/), [pytest-socket](https://pypi.org/project/pytest-socket), [nock](https://www.npmjs.com/package/nock)
- [MADR](https://adr.github.io/madr/)
