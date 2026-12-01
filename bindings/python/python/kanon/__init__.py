"""Kanon: documentation that can't drift from the code."""

from importlib.metadata import version as _version

from kanon.steps import given, then, when

__version__ = _version("kanon")

__all__ = ["given", "then", "when"]
