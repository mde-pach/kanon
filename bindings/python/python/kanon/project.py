"""The project as Kanon's core sees it: configuration, folders and test levels."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path, PurePosixPath

from kanon import _kanon


@dataclass(frozen=True)
class TestPlace:
    """Where a file inside a tests folder sits."""

    owner: str
    level: str | None


@dataclass(frozen=True)
class Project:
    """A project with a ``kanon.toml``."""

    root: Path
    source: str
    tests: str
    local_hosts: tuple[str, ...]
    files: dict[str, TestPlace | None]

    def relative(self, path: str | Path) -> str | None:
        """Return a path relative to the root with ``/`` separators, or ``None`` outside it.

        Args:
            path: An absolute or relative path.

        Returns:
            The relative path, or ``None`` when the path is outside the project.
        """
        try:
            return PurePosixPath(Path(path).resolve().relative_to(self.root)).as_posix()
        except ValueError:
            return None

    def place(self, path: str | Path) -> TestPlace | None:
        """Return where a file sits in a tests folder, or ``None`` for other files.

        Args:
            path: The file.

        Returns:
            Its owner folder and level, or ``None``.
        """
        relative = self.relative(path)
        return self.files.get(relative) if relative else None

    def folder_of(self, relative: str) -> str:
        """Return the folder a file belongs to as a unit.

        Args:
            relative: A path relative to the root.

        Returns:
            The owner folder for a file in a tests folder, or the file's own folder.
        """
        place = self.files.get(relative)
        if place is not None:
            return place.owner
        return PurePosixPath(relative).parent.as_posix()


def load(cwd: str) -> Project | None:
    """Read the project that contains ``cwd``.

    Args:
        cwd: A folder inside the project.

    Returns:
        The project, or ``None`` when no ``kanon.toml`` is found.
    """
    text = _kanon.project(cwd)
    if text is None:
        return None
    data = json.loads(text)
    configuration = data["configuration"]
    files = {}
    for file in data["files"]:
        test = file.get("test")
        files[file["path"]] = TestPlace(owner=test["owner"], level=test["level"]) if test else None
    return Project(
        root=Path(data["root"]).resolve(),
        source=configuration["source"],
        tests=configuration["tests"],
        local_hosts=tuple(configuration["local_hosts"]),
        files=files,
    )
