---
status: accepted
date: 2026-12-03
---

# An entry point's interface command is run, and its output shown

## Context and Problem Statement

An entry point's `interface_docs` names where its interface is described: an OpenAPI page, or a command such as `shop --help`. Its page showed the command as text, so a reader of the `kanon` command's page saw `kanon --help` but not the commands and options it lists, and had to run it to find them. How should a command's interface show on its page?

## Considered Options

* The command, as text
* The command's output, written by hand in the entry point's README
* The command's output, from running it when the pages are written

## Decision Outcome

Chosen option: "The command's output, from running it when the pages are written", because the page then shows the interface as the stack describes it today, and can't drift from it as hand-written text would.

* An `interface_docs` that is a URL or an absolute path stays a link. Anything else is a command: it runs in the project's folder, and its output is shown under **Interface**, after the entry point's README, as a console session: `$ command`, then what it printed.
* The command is found as `uv run` and `bun run` find a project's commands: beside the running interpreter, such as a virtual environment's `bin`, and in `node_modules/.bin`, then on `PATH`.
* A command that fails stops the pages from being written, as a failing scenario does.

### Consequences

* Good, because a command's options are on its page, as its `--help` gives them.
* Bad, because writing the pages runs a command the project names, so it must be quick and have no side effects.
