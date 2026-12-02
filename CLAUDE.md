# Kanon: instructions for building the project

Kanon is a documentation-and-testing framework for Python and TypeScript projects. It governs a project's whole documentation: scenarios, doc comments, decision records, generated pages and hand-written docs. Its job is to make drift between documentation and code difficult or impossible. It is implemented across three repositories (see below) and not released yet: nothing is published to PyPI or npm without the owner's go.

## Read first

1. `README.md`: what Kanon is, for its users. It also becomes Kanon's own documentation home page.
2. `docs/design.md`: the specification. Every rule is marked Decided, Decided by Claude at the owner's request, or Draft.
3. `docs/repository-layout.md`: Kanon's three repositories and the conventions for naming their parts.
4. `docs/decisions/`: every decision taken since the design; where the design and a record differ, the record wins.
5. `mockup/`: the reviewed generated pages, shown as Kanon's documentation of itself. Open `mockup/home.html` in a browser. These pages define what the generated Markdown must render to under MkDocs Material.

## Decisions already taken (do not reopen them without the owner)

All decisions are MADR records in `docs/decisions/`. The structural ones:

- A core repository and one repository per language (ADR-0011, superseding ADR-0008): [kanon](https://github.com/mde-pach/kanon) (this one: the Rust crates, the shared features, the decision records), [kanon-py](https://github.com/mde-pach/kanon-py) and [kanon-ts](https://github.com/mde-pach/kanon-ts). Each package pins this repository as a Git submodule at `core/`.
- Published names: `kanon` on PyPI (CLI, pytest plugin through `pytest11`, MkDocs plugin), and `@kanon/core`, `@kanon/vitest`, `@kanon/jest` and `@kanon/vitepress` on npm (ADR-0009).
- Gherkin is parsed only by Cucumber's official parsers, in the packages. The core receives Cucumber Messages (ADR-0010).
- The core writes the pages as a model (`pages.json`); each package renders it with its language's tools: MkDocs Material for Python, VitePress with TypeDoc for TypeScript (ADR-0012).
- Decision records list every option considered; only accepted decisions are recorded.

## Working rules from the owner (follow them strictly)

- **Discuss before deciding.** Never take a structural or naming decision alone. Propose, cite, and wait for an answer. Small implementation choices inside an agreed design are fine.
- **Use standards wherever they exist.** "We MUST use as much standard as possible, this is the whole point." Before naming or designing anything, find what established tools do and cite them.
- **Plain, real words. No invented terms.** Use Cucumber, pytest, MADR and Cargo vocabulary as those projects use it.
- **Generated output must match the reviewed mockup exactly** (the page format, rendered by each package's documentation tool). Invent nothing that the design does not specify: no extra sentences, links, counts, overview pages or maps.
- **No duplication.** No page or section may repeat what the navigation, the theme or another page already shows.
- **No tables in generated content.** Use headings, lists and short lines.
- **Pages must be minimal and readable.**
- **Report before fixing when asked to review.** If the owner asks for issues, list them; do not fix them unasked.
- **AI agents are not a target audience.** Do not design features or wording for them.

## Working on Kanon

- Kanon's behaviour is the shared `.feature` files in `compatibility/features/`. A change to behaviour starts there, then the core, then each package moves its pin to the new core commit.
- `cargo test` and `cargo clippy --all-targets -- -D warnings` for the core. `scripts/docs.sh` runs the shared features through both packages against this checkout and builds the site; CI runs it on every change.
- Each package's own CI runs the shared features with its steps, `kanon check` on itself, and builds its site from a passing run.
- Releases run only on version tags, and need the owner's go.

## Dogfooding

Kanon passes its own checks, in each repository. Its Rust crates are tested with `cargo test`, because Kanon itself supports Python and TypeScript, not Rust. Its behaviour is specified by the shared `.feature` files run through both packages, and each site is built by Kanon from a passing run. Note that the mockup shows an earlier, Python-only folder layout (`src/kanon/decisions/` and so on). The page format is what was reviewed, not those folder names.

## Reference links

- Design doc (live): https://claude.ai/artifact/Bmpr67RrHHtkkKQ5Wo3wFu
- Mockup (live): https://claude.ai/artifact/M7yy9GRoYYPJbeHm5FfNY7
- How generated documentation is organised: https://claude.ai/artifact/1hjQQqaixreBmDv6Uz8TZe
- Original experiment: https://claude.ai/artifact/PMkwGJnNGUhifg3rtwrVAw

The copies in this bundle were made on 1 Dec 2026. They match the live design doc and mockup.
