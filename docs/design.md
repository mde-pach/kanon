# Kanon: design

Kanon covers a project's whole documentation: doc comments, scenarios, decision records, custom documents and the pages generated from them. Every test is a Gherkin scenario, so the tests are documentation too. Each piece sits next to what it describes and is kept true by a mechanism, never by someone remembering to update it.

Each rule carries one of three marks:

- **Decided**: settled in discussion with the project owner.
- **Decided by Claude at the owner's request**: the owner asked Claude to choose. It can be reversed.
- **Draft**: written by Claude for review, not agreed.

This file is the reference specification. Decisions recorded since it was written are in `docs/decisions/`; where the two differ, the records win. `repository-layout.md` covers Kanon's repositories and names.

## Purpose and scope

The framework governs all of a project's documentation, doc comments included. *Decided.* Its aim is to make drift difficult or impossible. Each piece is generated from the code, executed as a test, or checked by a rule. Decision records are held true by the scenarios tagged with them. *Decided.*

Supported languages: Python and TypeScript, backend and frontend. *Decided.*

**What it covers**

- Every form of project documentation: doc comments, scenarios, decision records, generated pages, and custom documents a project adds.
- Every test, written as a Gherkin scenario, at any level.
- Where scenarios, step definitions and fixtures live, and what each test level may use.
- Checks that refuse forbidden boundary crossings, before and during test runs.
- Markdown pages arranged from all of the above, and rendered with existing tools.

## Vocabulary

Every term is used in its common meaning. Where a term comes from a specific source, the source is named.

| Term | Meaning here |
| --- | --- |
| Entry point | A place where something outside the project calls in: a CLI command, an HTTP route, a queue consumer, a scheduled job, a web app's route or page, a library's public API. |
| Folder | A source folder and the files directly in it, not its subfolders. It is the unit of a unit test. |
| Unit test | Tests a folder's code. Code inside the folder runs for real. Code it uses from other folders is replaced by test doubles. |
| Integration test | Tests a folder's code with the code it uses from other folders running for real (Martin Fowler's broad and narrow integration tests). |
| Functional test | An integration test in an entry point's folder. It drives the entry point as a user would. |
| Third-party service | A service the project does not run itself, reached by an outgoing connection: an email provider, a payment service, another company's API. Services the project runs in its own stack (a database, a broker, its own mail server) are local. |
| Test double | A stand-in for real code in a test: a fake, stub or mock (Meszaros). |
| Dependency injection | Passing a dependency in (as a constructor or function argument) rather than importing it directly. |
| Patching | Replacing an imported dependency at test time (`unittest.mock.patch`, `vi.mock`). |
| Feature file | A `.feature` file written in Gherkin, Cucumber's plain-language format for scenarios. Every test in the project is a scenario in such a file. |
| Decision record | A dated record of why something was decided (Nygard). It is replaced by a newer record rather than edited, and written in the MADR 4.0 format. |
| Doc comment | Documentation written in the code next to what it describes: a docstring in Python (PEP 257), a TSDoc comment in TypeScript. |

## Documentation forms

Every piece of documentation the framework governs has a source, and a mechanism that makes drift difficult. Custom documents a project adds are included as written. *Draft.*

| Documentation | Written by | Lives in | Kept true by |
| --- | --- | --- | --- |
| Doc comments (docstrings, TSDoc) | contributors | the code they describe | linters, which check them against the signatures where present; they are updated with the code they sit beside |
| Scenarios (every test) | contributors | `.feature` files in `__tests__/` beside the code, at every level | being executed as tests |
| Decision records | contributors | `docs/decisions/` | the scenarios tagged with them; superseded instead of edited |
| Project structure (layout, levels, boundaries) | the framework | the repository itself | checks before and during test runs |
| Entry-point pages, folder pages, decision pages | the framework | generated Markdown | regeneration from all of the above, only from a passing run |
| Interface docs (OpenAPI, CLI help) | the stack | wherever the stack serves them | the stack generating them; pages link to them |
| Custom documents (guides, onboarding) | contributors | folders the project declares | inclusion as written |
| README files (the root one is Home; a folder's README gives its page title and introduction) | contributors | the repository root and any folder | checks on their links and `@adr-` references; inclusion as written |

## Doc comments

Doc comments are part of the documentation. They are optional. Where one exists, existing linters check its structure against the code. *Decided.*

| | Python | TypeScript |
| --- | --- | --- |
| Format | Docstrings (PEP 257), one section style per project: Google, NumPy or Sphinx | TSDoc comments |
| Checked by | pydoclint: the arguments, returns and raises sections must match the signature | eslint-plugin-jsdoc: `check-param-names` matches `@param` names to the parameters |
| Applies to | every doc comment present | every doc comment present |

**What the checks cannot see.** Whether a description is still right. That rests on the comment sitting next to the code it describes, and on the change showing in review.

**Doc comments never name a decision.** They are code, and code never names a decision record.

**Where they are shown.** In the API section of their folder's page, after its scenarios, steps and fixtures. Existing tools render them: mkdocstrings for Python first, then Sphinx, and TypeDoc with its Markdown plugin, later. The framework arranges their output. *Decided.*

Tool notes:

- pydoclint covers 39 rules, against Ruff's 7 `DOC` rules. It has a baseline mode for existing codebases.
- eslint-plugin-jsdoc's `check-param-names` compares a function's parameter names with its `@param` names.

## Project layout (of a project using Kanon)

Scenarios, their step definitions and their fixtures live in a `__tests__` folder beside the code they cover. It is split into `unit/` and `integration/`, and any folder can hold either level.

```
src/lending/
├── entrypoints/                      declared entry point
│   ├── cli.py
│   └── __tests__/integration/        functional: scenarios drive the entry point
│       ├── borrowing.feature
│       ├── borrowing_steps.py        step definitions
│       └── conftest.py               fixtures for this level
├── service.py
├── __tests__/
│   ├── conftest.py                   fixtures and steps shared by both levels
│   ├── unit/lending.feature          other folders replaced
│   └── integration/lending.feature   other folders real
├── domain/
│   ├── rules.py
│   └── __tests__/unit/fees.feature   tagged @adr-0002
└── adapters/
    ├── jsonfile.py
    ├── external/smtp.py              outgoing service: no test may import it
    └── __tests__/integration/storage.feature
docs/decisions/                       decision records
docs/guides/                          custom documents, declared in the configuration
```

| Rule | Status |
| --- | --- |
| A `__tests__` folder holds only `.feature` files, step definitions and fixtures | Decided |
| `__tests__/unit/` and `__tests__/integration/` may appear in any folder | Decided |
| Fixtures and steps for one level go in that level's subfolder; shared ones go in `__tests__/` | Decided |
| The unit is a folder's own files, not its subfolders; when code moves, its scenarios move with it | Decided |
| Entry points are declared by path; nothing is inferred | Decided |
| `.feature` files may appear at any level | Decided |
| Every `.feature` file in a `__tests__` folder is collected and run, with no registration file | Draft |
| Outgoing-service adapters go under an `external/` folder | Draft |
| Decision records go in `docs/decisions/`, or the folder the configuration names | Decided (ADR-0013) |
| Custom documents go in folders the configuration declares | Decided |

## Test levels

A scenario's level is set by the subfolder it sits in. Both levels run the same way. The only difference is whether code from other folders is real. *Decided.*

| Level | Code in the folder | Code from other folders | Outgoing services | Local network |
| --- | --- | --- | --- | --- |
| Unit | real | replaced by test doubles | replaced | not needed |
| Integration | real | real | replaced | allowed |
| Functional | an integration scenario whose folder is an entry point | | | |

**No end-to-end tests in the repository.** Every test is blocked from opening an outgoing connection. Services the project runs in its own stack (a database, a broker, its own mail server) are local, and integration scenarios may use them. A service the project does not run is replaced by a fixture. *Decided.*

**What a unit scenario checks.** The inputs and outputs of the folder's code. Helpers inside the folder are never mocked. *Decided.*

**How the outside is replaced.** Code from the same folder runs for real. Code from any other folder is replaced by a test double: injected where the code allows it, patched where it does not. *Decided.*

**What a test may call.** At both levels, steps call only code from their own folder. Importing types, interfaces and fixtures from elsewhere is allowed. *Decided.* At an entry point, this makes functional scenarios black-box tests: they call only the entry point.

**How type-only imports are recognised.** TypeScript marks them (`import type`). Python needs a convention: for example, imports inside `if TYPE_CHECKING:`, or interfaces kept in their own module. *Draft.*

**Frontend.** The same levels apply, with the usual tools. *Draft.*

- Entry points are the app's routes or pages, declared by path.
- Unit scenarios render a component or call a hook, with other folders mocked (Testing Library).
- Integration scenarios render components with their real children from other folders.
- Functional scenarios render a route and drive it through user actions, in jsdom or vitest's browser mode.
- The backend API is an outgoing service for the frontend. It is replaced by MSW handlers provided as fixtures.

## Scenarios in Gherkin

Every test is a Gherkin scenario. The `.feature` file holds the expectation; step definitions and fixtures hold the implementation. Refactoring the implementation leaves the expectations untouched. *Decided.*

The same `.feature` file and step text run identically in Python and TypeScript, because both sides use Cucumber's official Gherkin parser and Cucumber Expressions. *Decided.* The Rust core does not parse Gherkin: it receives the official parser's output as Cucumber Messages from the wrapper. *Decided.*

| | Python | TypeScript |
| --- | --- | --- |
| Runner | pytest | vitest and Jest |
| Gherkin layer | pytest-bdd (*decided*) | Kanon's own port, built on `@cucumber/gherkin` and `@cucumber/cucumber-expressions` (*decided*) |
| Collection | a pytest plugin collects every `.feature` file and hands it to pytest-bdd (*draft*) | the port registers every `.feature` file with the runner (*draft*) |
| Step syntax | Cucumber Expressions, through a small pytest-bdd parser (*draft, tested*) | Cucumber Expressions |
| Setup for steps | pytest fixtures | vitest and Jest fixtures (`test.extend`), passed to steps by the port |
| One test per | scenario | scenario |
| Given and Then with the same text | different steps | different steps |
| Missing or duplicate step | fails | fails |

**Why Kanon has its own port in TypeScript.** No existing tool passes the runner's fixtures to steps. Parsing and matching still come from Cucumber's official packages. The port only turns scenarios into native tests and hands them fixtures.

**Same behaviour in both languages.** Scenario Outlines with example tables, Background, Rule, data tables, doc strings and non-English keywords must behave identically. A shared set of `.feature` files with expected results runs against both implementations. *Draft.*

**Tags.** `@adr-NNNN` tags link a scenario to the decision it implements, at any level. They are allowed only in `.feature` files. *Decided.*

**Recording expected results.** When the code's current behaviour is the one to enforce, a run can write a scenario's expected values from that behaviour (approval testing). The recorded values show in the `.feature` diff like any other change. *Decided* (concept).

**Writing style.** Every standard Gherkin form is allowed. The documented way is `Background` for shared setup, and `Scenario Outline` with an `Examples` table for many cases of one rule. Scenarios written out in full remain valid, since they are plain Gherkin. *Decided.*

**Known limits to resolve**

- The pytest-bdd parser hands parameters to steps as `arg0`, `arg1` instead of the step function's own names.
- The Jest side of the port is untested.

## Decision records

A decision record is held true by the scenarios tagged with it. Code is decision-agnostic: the only link runs from a scenario to the decision it implements. *Decided.*

| Link | Allowed |
| --- | --- |
| `.feature` file at any level → decision record (`@adr-NNNN` tag) | yes |
| Source code, step definitions and fixtures → decision record | no, refused by a check |

**Status.** Recording a decision means it is accepted. Its status changes only once, to superseded, when a newer record replaces it. *Decided.*

**Format.** MADR 4.0, the maintained Markdown format for decision records, which already keeps records in `docs/decisions/`. *Decided by Claude at the owner's request.*

- Each record is `NNNN-title.md`.
- YAML front matter holds `status` and `date`.
- The sections are MADR's: Context and Problem Statement, Considered Options, Decision Outcome ("Chosen option: …, because …"), Consequences.
- Kanon accepts only two of MADR's statuses: `accepted` and `superseded by ADR-NNNN`.
- A record is never edited after it is recorded, except to mark it superseded.

**Checks on decision records**

- Every recorded decision that is not superseded must be tagged by at least one scenario. One with no scenario fails. *Decided.*
- A tag pointing at a superseded decision fails, so scenarios still enforcing an abandoned decision are found. *Decided.*
- Front matter holds a status and a date. A superseded record's status names its successor (superseded by ADR-NNNN). *Decided by Claude at the owner's request.*

## Enforcement

Every rule fails with an error when a forbidden boundary is crossed. Each is checked either before tests run or while they run.

| Rule | Checked | Status |
| --- | --- | --- |
| A `__tests__` folder holds only `.feature` files, step definitions and fixtures, under `unit/` or `integration/` | before tests | Decided |
| Steps call only code from their own folder (types, interfaces and fixtures exempt) | before tests | Decided |
| Source code, step definitions and fixtures included, never name a decision record | before tests | Decided |
| Every decision record that is not superseded is tagged by at least one scenario | before tests | Decided |
| No tag points at a superseded decision record | before tests | Decided |
| Doc comments, where present, match their signatures | before tests | Decided |
| Links and `@adr-` references in READMEs and custom documents resolve | before tests | Decided |
| Every `.feature` file in a `__tests__` folder is collected | before tests | Draft |
| Declared entry points exist | before tests | Draft |
| Production code never imports from a `__tests__` folder | before tests | Draft |
| Only entry points wire outgoing-service adapters; tests never import them | before tests | Draft |
| Integration scenarios do not patch or replace in-repo code | before tests | Draft |
| No test opens an outgoing connection; integration scenarios may use the local network | while tests run | Decided |
| A unit scenario never runs code from another folder | while tests run | Decided |

**Block network.** Every connection is blocked except to local hosts. Python uses pytest-socket with its allowed hosts; TypeScript uses a setup file.

**Unit isolation.** Kanon records which code each unit scenario executes, and fails a scenario that ran another folder's code.

- Python: per-test coverage, using pytest-cov test contexts.
- TypeScript: V8 coverage through Node's inspector, snapshotted before and after each test.
- Code that runs at import time is not attributed to any test.
- The cost is slower unit runs.

**Shown for review, not checked.** The change in documented behaviour, as a diff of the generated Markdown, and scenario counts per level and per folder.

Rule names and error messages are settled as cases arise. *Decided.*

## Generated pages

The framework arranges Markdown pages from the project's files and renders their parts with existing tools. Pages are generated only from a run in which every scenario passes. The core arranges the pages as a model, `pages.json`, and each package renders it with its language's tools: MkDocs with the Material theme and mkdocstrings for Python, VitePress with TypeDoc for TypeScript (ADR-0012). *Decided.* The pages below were reviewed on the mockup (`mockup/` in this bundle). *Decided.*

```text
Home                the project's README.md, or docs/index.md when it exists
<custom documents>  included as written
Reference
  <entry point>     one page per declared entry point, named by its declaration
  Code reference    one page per folder, nested as the folders are
Decisions           every decision record, then one page per record
```

**Structure**

- Home is the root `README.md`, included unchanged. `docs/index.md` replaces it when it exists. *Decided.*
- Custom documents are included as written. How they are grouped in the navigation is open.
- Reference has no landing page. It opens on the first entry point, because the navigation already lists every page. *Decided.*
- Entry points keep their declared order. Folder pages follow the folder tree, alphabetically. *Decided.*
- A folder's `README.md` gives its page title (its first heading) and introduction (the rest). Without one, the title is the folder name and the introduction is the folder's doc comment. *Decided.*
- Links and `@adr-` references in READMEs and custom documents must resolve. A broken one fails the run. *Decided.*
- The group of folder pages is called "Code reference", the label used by the mkdocstrings recipe. *Decided by Claude at the owner's request.*
- No page repeats what the navigation or the theme already gives: no overview page, no map page, no feature index, no counts. Search comes from the theme. *Decided.*
- Generated content is headings, lists and short lines, never tables. Hand-written content keeps whatever it contains. *Decided.*

**Entry-point and folder pages.** *Decided.*

1. The title, then one line: the folder's path, the folders it reaches or is reached from (worked out from imports), and the interface docs link when the entry point declares one.
2. The introduction.
3. One section per Feature, with one line under its heading. That line gives the level (on folder pages only, since every scenario at an entry point is functional), the file, and the Feature's tags as links to their decision records.
4. A Background is shown once, under its Feature or Rule. A Rule is a sub-heading with its scenarios beneath it. Each scenario is a heading followed by its steps as a list, one step per line.
5. A Scenario Outline shows its steps with the column names in place. Each Examples block is a collapsed block named after it. Inside, each example is written out as its own list of steps, with that row's values in bold.
6. Every step links to its definition in the Steps section.
7. **Steps**: each step definition, with its keyword, its Cucumber Expression, its file and line, the fixtures it uses, and its doc comment.
8. **Fixtures**: each fixture, with its file, its scope, the fixtures it depends on, its doc comment, and the steps that use it. A fixture from a library (such as pytest's `pytester`) links to that library's documentation.
9. **API**: the folder's doc comments, rendered by mkdocstrings with parameters as lists.

**Decisions.** *Decided.*

- The index shows every record in number order. Each entry gives:
    - its title, linking to the full record;
    - its status: Accepted, or Superseded by ADR-NNNN with a link (a record that replaces another says so);
    - its date;
    - the "Chosen option" sentence of its Decision Outcome.

    Superseded records stay in the list, greyed out.

- A record's page shows the record as written, then "Scenarios tagged @adr-NNNN". These are the scenarios carrying the tag, grouped by the page they appear on, with their level.

Collapsed blocks use pymdownx.details in MkDocs. Each later adapter needs its own equivalent.

## Configuration

*Draft, written by Claude at the owner's request.* There is one file, in the same format for Python and TypeScript projects. In it, a project states:

- where its entry points are and what each is called;
- which hosts count as local;
- where its custom documents live.

```toml
# kanon.toml
source = "src"
tests = "__tests__"                    # folder name; unit/ and integration/ inside
local_hosts = ["localhost", "db"]      # integration scenarios may connect here; anything else is outgoing

[[entrypoint]]
name = "Command line"                  # its page title in Reference
path = "src/lending/entrypoints"       # functional scenarios live in its __tests__/integration/
interface_docs = "lending --help"      # optional: where the stack documents this entry point

[[entrypoint]]
name = "HTTP API"
path = "src/lending/api"
interface_docs = "/docs"               # e.g. FastAPI's own page, linked from the docs

decisions = "docs/decisions"           # optional: the decision records' folder (ADR-0013)

[docs]
output = ".kanon"                      # where the page model, pages.json, is written
include = ["docs/guides"]              # custom documents, included as written
```

Everything else has a default and is derived from the layout. No option changes the test levels, the import rule or the network rule: those are the framework's point.

## Adoption

*Draft, written by Claude at the owner's request.* An existing project starts with a recorded baseline of today's violations. The baseline may shrink but never grow, the way PHPStan's baseline works.

1. `kanon check` runs every rule and lists the violations.
2. `kanon baseline` writes them to `.kanon-baseline.json`, keyed by rule and file rather than by line, so ordinary edits keep it valid.
3. From then on, `check` fails only on violations missing from the baseline.
4. When a recorded violation disappears, its entry is removed, so the baseline only shrinks.

## Packaging and implementation

**A Rust core, and a package in each host language, each in its own repository (ADR-0011, superseding ADR-0008).** *Decided.* This settles the earlier open question "one implementation or two": anything that reads the project without running it is written once, in Rust.

- **Rust core (static work):**
    - configuration and project discovery;
    - the folder layout and test levels;
    - the import graph and the import rule for Python and TypeScript;
    - decision records and `@adr-` tags;
    - link checks;
    - diagnostics and the baseline;
    - arranging the pages as a model (ADR-0012);
    - the `kanon check`, `kanon baseline` and `kanon pages` commands.

    The core reads scenarios as Cucumber Messages produced by the official parser in the wrapper; it never parses Gherkin itself.

- **Python wrapper (PyO3 + maturin):** everything that must run inside pytest, namely:
    - the pytest plugin;
    - `.feature` collection into pytest-bdd;
    - the Cucumber Expressions parser for pytest-bdd;
    - block network (pytest-socket);
    - per-test coverage for unit isolation;
    - the MkDocs plugin that renders the pages.
- **Node wrapper (napi-rs):** the binding to the core, plus the Gherkin port shared by the runner packages.
- **Both wrappers** parse `.feature` files with Cucumber's official parser and hand the Cucumber Messages to the core.
- **Runner packages (plain TypeScript):** vitest and Jest integration, block network, and V8 coverage for unit isolation.
- **`@kanon/vitepress`:** renders the pages for VitePress, with TypeDoc for the API.
- **Doc comments:** pydoclint and eslint-plugin-jsdoc, configured by the framework.

**Shared by every wrapper:** the configuration format, the meaning of every rule, and the page model. A shared set of `.feature` files with expected results runs against every wrapper. *Draft.*

The repositories and the conventions for naming their parts are in `repository-layout.md`.

## Open questions

- **What counts as local.** Loopback only, or also hosts the project declares? The draft configuration proposes a declared list.
- **Ideas from the earlier prototype (ATF) still to carry over.** Preconditions declared as typed data, and data lineage.
- **Cost of per-test coverage.** How much slower unit runs get, and whether isolation is checked on every run or in CI only.
- **Type-only imports in Python.** Which convention marks them, so the import rule can exempt them.
- **pytest-bdd parameter names.** Pass Cucumber Expression values under the step function's own parameter names, not `arg0`.
- **Docstring style.** Whether the framework fixes one Python docstring style or lets each project choose.
- **Custom documents in the navigation.** How hand-written documents are grouped: one section, one section per folder of `docs/`, or another way.
- **Rules in headings.** A Rule as a sub-heading pushes its scenarios one level deeper. The alternative is a labelled block, with scenarios kept at the same level.
- **Label of the folder pages.** "Code reference" for every project, or "API reference" for libraries.
- **Tags other than `@adr-`.** Whether project tags get an index page.
- **Collapsed blocks outside MkDocs.** What each later adapter uses for collapsed Examples blocks.
- **Page addresses when code moves.** Proposal: Kanon records the published page paths. A path that vanishes fails the run until a redirect is declared, and the adapter writes it (mkdocs-redirects).
- **Folders without scenarios.** Whether they get a page with their API only, or no page. Also, whether a folder with no code of its own gets a page.
- **`.feature` files outside code folders.** Proposal: treat such a folder like any other in the Code reference tree, with no imports.
- **Tutorials backed by scenarios.** Proposal: hand-written tutorials whose steps are scenarios that must pass, through a convention such as `docs/tutorials/*.feature`.

## Evidence

The rules were tried on Shelf, a small lending service built twice (Python and TypeScript) and broken on purpose 17 times.

- **17 deliberate breaks per language.** 15 failed a check in both languages. The 2 not caught were a rule changed together with its spec, and a wrong "why" in prose.
- **The same `.feature` file in six Gherkin tools.** It ran unchanged in all six. The tools differ on setup, step matching and runner.
- **A vitest prototype passing fixtures to steps.** 4 scenarios passed, and steps received a normal `test.extend` fixture.
- **pytest-bdd with a Cucumber Expressions parser.** 4 scenarios passed, using the same step text as TypeScript.
- **Unit isolation in vitest through Node's inspector.** A unit test calling another folder's code failed, naming the files. Imports at load time were not counted.

## Sources

- [Docs True by Construction](https://claude.ai/artifact/PMkwGJnNGUhifg3rtwrVAw): the experiment page
- [Kanon documentation mockup](https://claude.ai/artifact/M7yy9GRoYYPJbeHm5FfNY7): the reviewed pages (copied into `mockup/`)
- [Kanon: how generated documentation is organised](https://claude.ai/artifact/1hjQQqaixreBmDv6Uz8TZe): the approaches compared
- [MADR](https://adr.github.io/madr/)
- [gherkin-official (Python)](https://pypi.org/project/gherkin-official/), [pytest-bdd](https://pypi.org/project/pytest-bdd/)
- [Vitest test context and fixtures](https://vitest.dev/guide/test-context)
- [mkdocstrings recipes](https://mkdocstrings.github.io/recipes/)
- [Diátaxis: reference](https://diataxis.fr/reference/)
- [Serenity BDD living documentation](https://serenity-bdd.github.io/docs/reporting/living_documentation)
- [Google developer documentation style guide: tables](https://developers.google.com/style/tables)
