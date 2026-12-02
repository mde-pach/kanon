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
include = []                            # documents or folders of documents, included in this order
```

A project whose integration scenarios use services from Docker Compose names them:

```toml
local_hosts = ["localhost", "db", "queue"]
```

## Entry points

An entry point is where something outside the project calls in: a command, an HTTP route, a
page. Each one is declared, in the order its page takes in "What it does":

```toml
[[entrypoint]]
name = "Command line"                   # the title of its page
path = "src/shop/cli"                   # its folder
interface_docs = "shop --help"          # optional: where its interface is described
```

Its integration scenarios drive it as a user would, and its page lists them in "What it does". Its page
shows `interface_docs` as a link when it is a URL or an absolute path, and as written
otherwise, such as a command to run.

## What no setting changes

No setting lets a unit scenario open a network connection, changes the test levels, or lets
steps call code outside their own folder: those are what Kanon is for.

## Doc comments

Kanon runs each language's usual linter on doc comments itself; nothing needs installing or
configuring beyond the style.

- **Python**: pydoclint, in the docstring style set by `[tool.pydoclint]` in `pyproject.toml`
  (`google`, `numpy` or `sphinx`; pydoclint's default is `numpy`). Kanon checks the arguments,
  returns and raises sections, and leaves types to the signature.
- **TypeScript**: eslint-plugin-jsdoc's `check-param-names`, which matches `@param` names to
  the parameters.
