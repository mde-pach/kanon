# Kanon's own repositories

A core repository and one repository per language (ADR-0011, which supersedes ADR-0008). *Decided.* The names below are also decided: the owner approved the layout, then the renames suggested by the naming research.

## Layout

```
kanon/                       the core
  Cargo.toml                 one Cargo workspace (virtual manifest, members = ["crates/*"])
  crates/
    kanon/                   the `kanon` command (`kanon check`, `kanon baseline`)
    kanon_configuration/     configuration, folders, test levels, entry points
    kanon_imports/           import graph for Python and TypeScript, the import rule
    kanon_decisions/         MADR decision records and @adr- tags
    kanon_gherkin/           receives parsed scenarios as Cucumber Messages (GherkinDocument, Pickles)
    kanon_pages/             the generated Markdown pages
    kanon_diagnostics/       errors, messages, baseline
  compatibility/
    features/                shared .feature files (with expected results) every wrapper must pass
  docs/decisions/            Kanon's own MADR records

kanon-py/                    PyO3 + maturin; publishes `kanon` (CLI + pytest plugin via the pytest11 entry point)
  core/                      the core, as a Git submodule at a pinned commit
  src/                       the binding crate
  python/kanon/              the Python package
  compatibility/             step definitions that run the core's shared features

kanon-ts/
  core/                      the core, as a Git submodule at a pinned commit
  packages/
    core/                    napi-rs binding; publishes `@kanon/core`
    vitest/                  plain TypeScript; publishes `@kanon/vitest`
    jest/                    plain TypeScript; publishes `@kanon/jest`
```

**Published names.** *Decided.*

- On PyPI, `kanon` is a single distribution. It holds the `kanon` command, and the pytest plugin registered through the `pytest11` entry point.
- On npm, the packages are `@kanon/core`, `@kanon/vitest` and `@kanon/jest`.
- Check that these names are free before publishing anything.

**Wording.** *Decided.*

- The part that stops tests from opening outgoing connections is called **block network**, after pytest-recording's `--block-network` option.
- If finding scenarios and assigning their levels becomes a part of its own, it is called **collection**, as in pytest.

**What stays in the host languages.**

- The pytest plugin, the vitest and Jest integration, per-test coverage and blocking the network all stay there, because they hook into the test runner while tests run.
- Everything that only reads the project goes in the Rust core.

## Precedents for the approved shape

- **Flat `crates/` folder, names with a shared prefix.**
    - Ruff: `ruff_linter`, `ruff_diagnostics`, `ruff_workspace`; the CLI is in `crates/ruff`.
    - uv: `crates/uv` is the main binary crate.
    - Biome: `biome_cli`, `biome_configuration`, `biome_diagnostics`.
    - Oxc: `oxc_parser`, `oxc_linter`, `oxc_diagnostics`.
    - matklad, "Large Rust Workspaces": a flat `crates/` folder with a virtual manifest.
    - Microsoft Pragmatic Rust Guidelines, M-CRATES-FLAT-FOLDER: one workspace, all crates in one direct subfolder, relationships shown by prefixes rather than nesting.
- **Underscores in crate names.** RFC 940 makes Cargo turn `-` into `_` for the crate name, so an underscore name is the same string in `Cargo.toml` and in `use` statements. Biome, Oxc, swc, Rolldown and Ruff use underscores; uv uses hyphens.
- **`bindings/python` and `bindings/node`.** Hugging Face tokenizers has exactly `bindings/python` and `bindings/node`. swc also uses a `bindings/` folder.
    - Oxc instead uses `napi/`, and Polars uses `py-polars/`. Both are named after one language or after the binding tool, while Kanon has two host languages.
    - `node` follows tokenizers, and names the target rather than the tool (`python`, not `pyo3`).
- **`packages/` for npm packages.** Rolldown and Biome both use it.
- **Binding tools.** maturin builds PyO3 crates as Python packages. A napi-rs addon remains an ordinary Cargo crate inside the workspace.
- **Errors and messages.** `oxc_diagnostics`, `biome_diagnostics` and `ruff_diagnostics` all name this part "diagnostics".
- **Import rule.** import-linter checks "the imports between all the modules" against rules it calls contracts. Grimp builds the "import graph". Inside `kanon_imports`, call the data structure the import graph.
- **Decision records.** MADR now stands for "Markdown Any Decision Records". `docs/decisions/` and `kanon_decisions` use MADR's own wording. The tag stays `@adr-NNNN`, matching MADR's `superseded by ADR-NNNN`.

## Why these names

- **`kanon_configuration`:** Biome has `biome_configuration`, and uv has `uv-configuration`. `workspace` is rejected because Cargo and uv already use that word for something else.
- **`compatibility/features/`:** Cucumber's Compatibility Kit is a platform-agnostic set of acceptance tests for validating Cucumber implementations, and cucumber-js runs it from `compatibility/features`. A bare `features/` is Cucumber's default folder for a project's own specs, which would contradict Kanon's `__tests__/` rule.
- **`packages/vitest`, `packages/jest`:** Rolldown names each folder after the unscoped part of the package name.
- **`kanon` on PyPI:** Tach ships its pytest plugin inside its main package. PEP 8 asks for short, all-lowercase package names.
- **`@kanon/*` on npm:** the `@swc`, `@biomejs`, `@rolldown` and `@vitest` scopes. npm describes scopes as a way to group related packages.
- **Block network:** pytest-recording's option is `--block-network`. pytest-socket uses `--disable-socket`, and nock uses `disableNetConnect()`.
- **`kanon_pages`:** the output is Markdown pages handed to MkDocs, not a rendered site, so `render` or `docs` would describe something Kanon does not do.

## Gherkin parsing

*Decided.* `.feature` files are parsed only by Cucumber's official parsers: `gherkin-official` in Python and `@cucumber/gherkin` in JS. The wrapper parses each file and passes the result to the Rust core as Cucumber Messages, the official format (ndjson): a GherkinDocument for each file, and the Pickles compiled from it. The core never parses Gherkin itself.

- **Why:** Cucumber has no official parser in Rust; Rust is only on the wish-list in the cucumber/gherkin README. The community crate, cucumber-rs `gherkin`, makes no claim to pass Cucumber's official `testdata`. It produces no Pickles, and has a known Scenario Outline quirk. Using the official parsers means the pages and tag checks see exactly what the test run saw.
- **Consequence:** `kanon check` runs through the installed Python or Node package. That package parses the files and calls the core. Every project using Kanon has one of the two runtimes, because that is how Kanon is installed.
- **In the core:** the types that receive Cucumber Messages live in a `kanon_gherkin` crate, named after Cucumber's own project. Use the official message schema as is, and add no fields of Kanon's own.
- **Cucumber Expressions** (step matching) also come from the official packages on each side, as the design already says.

## Sources

- [RFC 940: hyphens considered harmful](https://rust-lang.github.io/rfcs/0940-hyphens-considered-harmful.html)
- [uv crates](https://github.com/astral-sh/uv/tree/main/crates), [Oxc AGENTS.md](https://github.com/oxc-project/oxc/blob/main/AGENTS.md), [Rolldown AGENTS.md](https://github.com/rolldown/rolldown/blob/main/AGENTS.md), [swc bindings](https://github.com/swc-project/swc/tree/main/bindings)
- [Hugging Face tokenizers](https://github.com/huggingface/tokenizers), [Polars](https://github.com/pola-rs/polars), [Ruff](https://github.com/astral-sh/ruff)
- [matklad: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html), [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)
- [maturin](https://www.maturin.rs/), [napi-rs manual setup](https://napi.rs/docs/introduction/manual-setup)
- [import-linter contract types](https://import-linter.readthedocs.io/en/stable/contract_types/), [Tach](https://docs.gauge.sh/)
- [pytest: writing plugins](https://docs.pytest.org/en/7.2.x/how-to/writing_plugins.html), [PEP 8](https://peps.python.org/pep-0008/), [name normalisation](https://packaging.python.org/en/latest/specifications/name-normalization/), [npm scopes](https://docs.npmjs.com/using-npm/scope.html)
- [cucumber/gherkin](https://github.com/cucumber/gherkin), [gherkin testdata](https://github.com/cucumber/gherkin/tree/main/testdata/good), [Cucumber Compatibility Kit](https://github.com/cucumber/compatibility-kit), [cucumber-js compatibility spec](https://github.com/cucumber/cucumber-js/blob/main/compatibility/cck_spec.ts)
- [cucumber-rs gherkin](https://docs.rs/gherkin), [cucumber crate](https://docs.rs/cucumber), [cucumber-rs cucumber-expressions](https://github.com/cucumber-rs/cucumber-expressions)
- [pytest-socket](https://pypi.org/project/pytest-socket), [nock](https://www.npmjs.com/package/nock)
- [MADR](https://adr.github.io/madr/)
