"""Doc comments, where present, match their signatures: checked by pydoclint.

Kanon configures pydoclint so that the arguments, returns and raises sections must match the
signature, and types are not repeated in docstrings. The docstring style (Google, NumPy or
Sphinx) is the project's own, read from ``[tool.pydoclint]`` in its ``pyproject.toml``.
"""

from __future__ import annotations

import ast
import tomllib
from pathlib import Path
from typing import Any

from pydoclint.visitor import Visitor

from kanon.project import Project

KANON_OPTIONS = {
    "argTypeHintsInDocstring": False,
    "checkReturnTypes": False,
    "checkYieldTypes": False,
    "checkClassAttributes": False,
}


def _style(root: Path) -> str:
    try:
        configuration = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError):
        return "numpy"
    return str(configuration.get("tool", {}).get("pydoclint", {}).get("style", "numpy"))


def check(project: Project) -> list[dict[str, Any]]:
    """Check the doc comments of every Python file in the project.

    Args:
        project: The project.

    Returns:
        Diagnostics, in the form the core reads.
    """
    style = _style(project.root)
    diagnostics = []
    for path in sorted(project.files):
        if not path.endswith((".py", ".pyi")):
            continue
        try:
            tree = ast.parse((project.root / path).read_text(encoding="utf-8"))
        except (OSError, SyntaxError, ValueError):
            continue  # the core reports syntax errors
        visitor = Visitor(style=style, **KANON_OPTIONS)
        visitor.visit(tree)
        for violation in visitor.violations:
            diagnostics.append(
                {
                    "path": path,
                    "line": violation.line or None,
                    "rule": "doc-comment",
                    "message": f"{violation.fullErrorCode}: {violation.msg}",
                }
            )
    return diagnostics
