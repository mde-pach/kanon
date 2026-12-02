# Configuration

Kanon reads `kanon.toml` at the project's root, the nearest one above the current folder. An
empty file is a valid configuration: every setting has a default. An unknown setting is an
error.

```toml
source = "src"                          # the project's code
tests = "__tests__"                     # the name of the folders that hold scenarios
local_hosts = ["localhost", "db"]       # hosts integration scenarios may connect to
decisions = "docs/decisions"            # the decision records' folder

[[entrypoint]]
name = "Command line"                   # the entry point's page title
path = "src/shop/cli"                   # its folder
interface_docs = "shop --help"          # optional: where the stack documents it

[docs]
output = ".kanon"                       # where the page model, pages.json, is written
include = ["docs/guides"]               # folders of documents included as written
```

| Setting | Default |
| --- | --- |
| `source` | `"src"` |
| `tests` | `"__tests__"` |
| `local_hosts` | `["localhost", "127.0.0.1", "::1"]` |
| `decisions` | `"docs/decisions"` |
| `entrypoint` | none |
| `docs.output` | `".kanon"` |
| `docs.include` | none |

No setting changes the test levels, the import rule or the network rule: those are what Kanon
is for.
