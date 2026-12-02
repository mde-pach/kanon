# Configuration

Kanon looks for `kanon.toml` in the current folder and the folders above it; the folder that
holds it is the project's root. An empty file is a valid configuration. An unknown setting is
an error.

Every setting below is shown with its default, except the entry point, which has none.

```toml
source = "src"                          # the project's code
tests = "__tests__"                     # the name of the folders that hold scenarios
local_hosts = ["localhost", "127.0.0.1", "::1"]   # hosts integration scenarios may connect to
decisions = "docs/decisions"            # the decision records' folder

[[entrypoint]]                          # one per entry point, in the order of the pages
name = "Command line"                   # the title of its page in Reference
path = "src/shop/cli"                   # its folder; its scenarios are functional
interface_docs = "shop --help"          # optional: a URL, a path or a command, shown on its page

[docs]
output = ".kanon"                       # where the page model, pages.json, is written
include = []                            # documents or folders of documents, included in this order
```

An entry point is where something outside the project calls in: a command, an HTTP route, a
page. Declared, it gets its own page in Reference, opening the section, and its scenarios are
functional: they drive it as a user would.

Unit scenarios open no network connection at all. No setting changes that, the test levels or
the rule that steps call only their own folder's code: those are what Kanon is for.

## Doc comments

Kanon checks doc comments with each language's usual linter, configured as that linter
expects.

- **Python**: pydoclint, in the docstring style set by `[tool.pydoclint]` in `pyproject.toml`
  (`google`, `numpy` or `sphinx`; pydoclint's default is `numpy`). Kanon checks the arguments,
  returns and raises sections, and leaves types to the signature.
- **TypeScript**: eslint-plugin-jsdoc's `check-param-names`, which matches `@param` names to
  the parameters.
