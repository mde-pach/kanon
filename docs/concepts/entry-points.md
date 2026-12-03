# Entry points

An entry point is where the outside world calls into the system: a command, an HTTP API, a page of an app. A project declares its entry points in [`kanon.toml`](../guides/configuration.md), by name and folder:

```toml
[[entrypoint]]
name = "HTTP API"
path = "src/lending/api"
interface_docs = "/docs"
```

Nothing is guessed: a folder is an entry point only when the configuration says so, and the check named `entry-point-missing` fails when a declared folder does not exist.

## Scenarios at an entry point

The scenarios in an entry point's `__tests__/integration/` folder use the system the way its users do: they send a request, run a command, click a button, and look at what comes back. Since [steps call only their own folder](isolation.md#steps-call-only-their-own-folder), they can use only what the entry point offers, so they describe the system from the outside, as a black box.

## Why declare them

The entry points are what people and other programs actually use. Declaring them lets the [documentation](documentation.md) open with **Entry points**: each entry point with its Features, written as its users would see them, before the inside of the system. Their `interface_docs`, such as an OpenAPI page or a command's `--help`, are linked from their page: Kanon doesn't describe an interface again where the stack already does.
