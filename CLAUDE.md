# Kanon: instructions for building the project

Kanon is a documentation-and-testing framework for Python and TypeScript projects. It governs a project's whole documentation: scenarios, doc comments, decision records, generated pages and hand-written docs. Its job is to make drift between documentation and code difficult or impossible. The design is finished. Nothing is implemented yet.

## Read first

1. `README.md`: what Kanon is, for its users. It also becomes Kanon's own documentation home page.
2. `docs/design.md`: the specification. Every rule is marked Decided, Decided by Claude at the owner's request, or Draft.
3. `docs/repository-layout.md`: how this repository is organised and the precedents behind it.
4. `mockup/`: the reviewed generated pages, shown as Kanon's documentation of itself. Open `mockup/home.html` in a browser. These pages define what the generated Markdown must render to under MkDocs Material.

## Decisions already taken (do not reopen them without the owner)

- One repository, with a Rust core and Python and TypeScript wrappers. The layout and names are in `docs/repository-layout.md`.
- Published names: `kanon` on PyPI (CLI + pytest plugin through `pytest11`), and `@kanon/core`, `@kanon/vitest` and `@kanon/jest` on npm.
- Gherkin is parsed only by Cucumber's official parsers, in the wrappers. The core receives Cucumber Messages.
- Record each of these as a MADR record in `docs/decisions/` as the first task.

## Working rules from the owner (follow them strictly)

- **Discuss before deciding.** Never take a structural or naming decision alone. Propose, cite, and wait for an answer. Small implementation choices inside an agreed design are fine.
- **Use standards wherever they exist.** "We MUST use as much standard as possible, this is the whole point." Before naming or designing anything, find what established tools do and cite them.
- **Plain, real words. No invented terms.** Use Cucumber, pytest, MADR and Cargo vocabulary as those projects use it.
- **Generated output must match the reviewed mockup exactly.** Invent nothing that the design does not specify: no extra sentences, links, counts, overview pages or maps.
- **No duplication.** No page or section may repeat what the navigation, the theme or another page already shows.
- **No tables in generated content.** Use headings, lists and short lines.
- **Pages must be minimal and readable.**
- **Report before fixing when asked to review.** If the owner asks for issues, list them; do not fix them unasked.
- **AI agents are not a target audience.** Do not design features or wording for them.

## Build order (suggested; confirm with the owner)

1. Write Kanon's own decision records in `docs/decisions/` (MADR 4.0, `status` and `date` front matter, only `accepted` or `superseded by ADR-NNNN`). Start from the decisions the mockup shows:
   - 0001: every test is a Gherkin scenario;
   - 0003: a recorded decision is accepted;
   - 0004: unit scenarios replace other folders;
   - 0005: outgoing connections are blocked;
   - 0006: pages come only from a passing run;
   - 0007: doc comments are optional but checked;
   - 0008: code never names a decision;
   - plus the decisions listed above: the repository layout, the package names and Gherkin parsing.

   Mockup record 0002 was an illustration of a superseded record. Do not copy it as real.
2. Scaffold the Cargo workspace, the bindings and the packages exactly as agreed. Set up the release workflows from the tools' own generators:
   - Python: `maturin generate-ci github`;
   - Node: the napi-rs package template's workflow, with `wasm32-wasip1-threads` as the fallback target.
   Before writing `kanon_imports`, pick the parsers it builds on, and tell the owner which ones and why:
   - TypeScript: Oxc's published parser (`oxc_parser`).
   - Python: Ruff's `ruff_python_parser` is the reference parser, but it is not a published, supported library (`publish = false` in Ruff's repository). Choose between depending on it through git at a pinned revision, the published RustPython parser, or a published fork.
3. Write the shared `.feature` files in `compatibility/features/` first. Kanon's own behaviour is specified as Gherkin scenarios, tagged `@adr-NNNN`, and the wrappers must pass them.
4. Rust core, in dependency order: `kanon_diagnostics` → `kanon_configuration` → `kanon_gherkin` → `kanon_decisions` → `kanon_imports` → link checks → `kanon_pages` → the `kanon` CLI (`check`, `baseline`).
5. Python wrapper: Gherkin parsing with `gherkin-official` and the hand-off of Cucumber Messages to the core, the pytest plugin, `.feature` collection into pytest-bdd, the Cucumber Expressions parser, block network (pytest-socket), and per-test coverage for unit isolation.
6. Node wrapper (parsing with `@cucumber/gherkin`, the hand-off to the core) and the vitest package (the port that passes `test.extend` fixtures to steps), then Jest.
7. MkDocs Material adapter (mkdocstrings, pymdownx.details). Compare its output against `mockup/`.

## Dogfooding

Kanon must eventually pass its own checks. Its Rust crates are tested with `cargo test`, because Kanon itself supports Python and TypeScript, not Rust. Its behaviour is specified by the shared `.feature` files run through both wrappers. Note that the mockup shows an earlier, Python-only folder layout (`src/kanon/decisions/` and so on). The page format is what was reviewed, not those folder names.

## Reference links

- Design doc (live): https://claude.ai/artifact/Bmpr67RrHHtkkKQ5Wo3wFu
- Mockup (live): https://claude.ai/artifact/M7yy9GRoYYPJbeHm5FfNY7
- How generated documentation is organised: https://claude.ai/artifact/1hjQQqaixreBmDv6Uz8TZe
- Original experiment: https://claude.ai/artifact/PMkwGJnNGUhifg3rtwrVAw

The copies in this bundle were made on 1 Dec 2026. They match the live design doc and mockup.
