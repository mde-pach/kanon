"""Unit isolation: a unit scenario never runs code from another folder.

Kanon records which code each unit scenario runs with coverage.py's dynamic contexts, the
mechanism pytest-cov's test contexts use, and fails a scenario that ran another folder's code.
Code that runs at import time is not attributed to any scenario.
"""

from __future__ import annotations

import re

import coverage

from kanon.project import Project


class UnitIsolationError(AssertionError):
    """A unit scenario ran code from another folder."""


class Recorder:
    """Records the code each unit scenario runs."""

    def __init__(self, project: Project) -> None:
        self.project = project
        self.coverage: coverage.Coverage | None = None

    def start(self, context: str) -> None:
        """Start recording one scenario.

        Args:
            context: The scenario's pytest node id.
        """
        if self.coverage is None:
            self.coverage = coverage.Coverage(
                data_file=None,
                source=[str(self.project.root / self.project.source)],
                config_file=False,
            )
            self.coverage.start()
        self.coverage.switch_context(context)

    def stop(self, context: str, owner: str) -> list[str]:
        """Stop recording one scenario and list the other folders' files it ran.

        Args:
            context: The scenario's pytest node id.
            owner: The scenario's folder.

        Returns:
            Files from other folders, relative to the root, sorted.
        """
        assert self.coverage is not None
        self.coverage.switch_context("")
        data = self.coverage.get_data()
        data.set_query_contexts([re.escape(context) + "$"])
        found = set()
        for measured in data.measured_files():
            if not data.lines(measured):
                continue
            relative = self.project.relative(measured)
            if relative is None or relative not in self.project.files:
                continue
            if self.project.files[relative] is not None:
                continue  # steps and fixtures, from any tests folder
            if self.project.folder_of(relative) != owner:
                found.add(relative)
        return sorted(found)

    def close(self) -> None:
        """Stop recording."""
        if self.coverage is not None:
            self.coverage.stop()
            self.coverage = None


def message(files: list[str]) -> str:
    """Word the failure.

    Args:
        files: The other folders' files the scenario ran.

    Returns:
        The message.
    """
    return "A unit scenario ran code from another folder: " + ", ".join(files) + ". Replace it with a test double."

