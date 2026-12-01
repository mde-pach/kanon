"""The ``kanon`` command."""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

from kanon import _kanon, doc_comments
from kanon.gherkin import parse
from kanon.project import load

COMMANDS_THAT_CHECK = ("check", "baseline")


def main(argv: list[str] | None = None) -> int:
    """Run ``kanon`` with the given arguments and return its exit code.

    Args:
        argv: The arguments, without the program name. Defaults to ``sys.argv[1:]``.

    Returns:
        The exit code: 0 when nothing is found, 1 for violations, 2 for errors.
    """
    arguments = sys.argv[1:] if argv is None else argv
    cwd = os.getcwd()
    found = _kanon.feature_files(cwd)
    messages = parse(Path(found[0]), found[1]) if found else ""
    extra: list[dict[str, object]] = []
    project = load(cwd)
    if project is not None and arguments[:1] and arguments[0] in COMMANDS_THAT_CHECK:
        extra = doc_comments.check(project)
    code, stdout, stderr = _kanon.run(arguments, cwd, messages, json.dumps(extra))
    sys.stdout.write(stdout)
    sys.stderr.write(stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())
