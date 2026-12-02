"""Parsing ``.feature`` files with Cucumber's official parser into Cucumber Messages."""

from __future__ import annotations

import json
from pathlib import Path

from gherkin.stream.gherkin_events import GherkinEvents


def parse(root: Path, uris: list[str]) -> str:
    """Parse feature files into newline-delimited Cucumber Messages.

    Args:
        root: The project root.
        uris: The files to parse, relative to the root, with ``/`` separators.

    Returns:
        One JSON envelope per line: each file's source, GherkinDocument and Pickles,
            or its parse errors.
    """
    events = GherkinEvents(GherkinEvents.Options(print_source=True, print_ast=True, print_pickles=True))
    lines = []
    for uri in uris:
        source = {
            "source": {
                "uri": uri,
                "data": (root / uri).read_text(encoding="utf-8"),
                "mediaType": "text/x.cucumber.gherkin+plain",
            }
        }
        for envelope in events.enum(source):
            lines.append(json.dumps(envelope, separators=(",", ":")))
    return "\n".join(lines) + "\n"

