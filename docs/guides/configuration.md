# Configuration

Kanon looks for `kanon.toml` in the current folder and the folders above it; the folder that
holds it is the project's root. An empty file is a valid configuration. An unknown setting is
an error.

Every setting, with its default:

```toml
source = "src"                          # the project's code
tests = "__tests__"                     # the name of the folders that hold scenarios
local_hosts = ["localhost", "127.0.0.1", "::1"]   # hosts integration scenarios may connect to
decisions = "docs/decisions"            # the decision records' folder

[docs]
output = ".kanon"                       # where the page model, pages.json, is written
include = []                            # documents or folders of documents, the "Guides", in this order
```

`docs/index.md`, when the project has one, opens "Guides"; the home page is always the root
`README.md`.

A project whose integration scenarios use services from Docker Compose names them:

```toml
local_hosts = ["localhost", "db", "queue"]
```

## Entry points

An entry point is where something outside the project calls in: a command, an HTTP route, a
page. Each one is declared, in the order its page takes in "Entry points":

```toml
[[entrypoint]]
name = "Command line"                   # the title of its page
path = "src/shop/cli"                   # its folder, or its file: "src/shop/cli.py"
interface_docs = "shop --help"          # optional: where its interface is described
```

Its integration scenarios drive it as a user would, and its page lists them in "Entry points". A file's
scenarios are the `.feature` files of its folder named after it: `cli.feature` for `cli.py`. Its page
shows `interface_docs` as a link when it is a URL or an absolute path. Otherwise it is a command:
Kanon runs it in the project's folder when it writes the pages, and the page shows its output under
"Interface". A command that fails stops the pages from being written.

## What no setting changes

No setting lets a unit scenario open a network connection, changes the test levels, or lets
steps call code outside their own folder: those are what Kanon is for.

## Doc comments

Kanon runs each language's usual linter on doc comments itself; nothing needs installing or
configuring.

- **Python**: pydoclint, in the style each file's docstrings are written in: Google, NumPy or
  Sphinx. A file whose docstrings have no sections is checked in the style set by
  `[tool.pydoclint]` in `pyproject.toml` (pydoclint's default is `numpy`). Kanon checks the
  arguments, returns and raises sections, and leaves types to the signature.
- **TypeScript**: eslint-plugin-jsdoc's `check-param-names`, which matches `@param` names to
  the parameters.
