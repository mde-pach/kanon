# Entry points

An entry point is where the outside world calls into the system: a command, an HTTP API, a page of an app. A project declares its entry points in [`kanon.toml`](../guides/configuration.md), by name and path: a folder, or a single file when that is all the entry point is, such as a command's module beside the library it ships with:

```toml
[[entrypoint]]
name = "HTTP API"
path = "src/lending/api"
interface_docs = "/docs"
```

Nothing is guessed: a folder or file is an entry point only when the configuration says so, and the check named `entry-point-missing` fails when a declared path does not exist.

## Scenarios at an entry point

The scenarios in an entry point's `__tests__/integration/` folder use the system the way its users do: they send a request, run a command, click a button, and look at what comes back. Since [steps call only their own folder](isolation.md#steps-call-only-their-own-folder), they can use only what the entry point offers, so they describe the system from the outside, as a black box.

A file's scenarios are in its folder's `__tests__` folder, named after it, as pytest's `test_cli.py` goes with `cli.py`: `cli.feature` for `src/shop/cli.py`. Its page shows them and its code; its folder's page keeps the rest.

## Why declare them

The entry points are what people and other programs actually use. Declaring them lets the [documentation](documentation.md) open with **Entry points**: each entry point with its Features, written as its users would see them, before the inside of the system. Their `interface_docs` show the interface as the stack describes it, not described again: an OpenAPI page is linked from their page, and a command such as `shop --help` is run when the pages are written, its output shown under **Interface**.
