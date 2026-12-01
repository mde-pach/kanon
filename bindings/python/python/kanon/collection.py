"""Collection: every ``.feature`` file in a tests folder's ``unit/`` or ``integration/``
subfolder becomes a pytest module, with its step definitions, and no registration file."""

from __future__ import annotations

import hashlib
import importlib.util
import sys
import types
from pathlib import Path

import pytest
from _pytest.fixtures import getfixturemarker

from kanon.project import Project, TestPlace

STEP_PREFIX = "pytestbdd_stepdef_"


def _import_file(path: Path) -> types.ModuleType:
    name = "kanon_steps_" + hashlib.sha1(str(path).encode()).hexdigest()[:16]
    if name in sys.modules:
        return sys.modules[name]
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    try:
        spec.loader.exec_module(module)
    except BaseException:
        del sys.modules[name]
        raise
    return module


def step_files(project: Project, feature: Path, place: TestPlace) -> list[Path]:
    """List the files whose step definitions and fixtures a feature file uses.

    These are the Python files in its level subfolder, at any depth, and the ones directly in
    the tests folder (shared by both levels). ``conftest.py`` files are left to pytest.

    Args:
        project: The project.
        feature: The ``.feature`` file.
        place: Where the feature file sits.

    Returns:
        The files, sorted.
    """
    tests = project.root / place.owner / project.tests
    level = tests / (place.level or "")
    files = [*level.rglob("*.py"), *tests.glob("*.py")]
    return sorted({path for path in files if path.name not in ("conftest.py", "__init__.py")})


class FeatureFile(pytest.Module):
    """A ``.feature`` file collected as a module of pytest-bdd scenarios."""

    project: Project
    place: TestPlace

    def _getobj(self) -> types.ModuleType:
        module = types.ModuleType("kanon_feature_" + hashlib.sha1(str(self.path).encode()).hexdigest()[:16])
        module.__file__ = str(self.path)
        self.step_files = step_files(self.project, self.path, self.place)
        for path in self.step_files:
            imported = _import_file(path)
            for name, value in vars(imported).items():
                if name.startswith(STEP_PREFIX) or getfixturemarker(value) is not None:
                    module.__dict__.setdefault(name, value)
        module.__dict__["_kanon_feature"] = str(self.path)
        code = compile(
            "from pytest_bdd import scenarios\nscenarios(_kanon_feature, features_base_dir='/')\n",
            str(self.path),
            "exec",
        )
        exec(code, module.__dict__)  # noqa: S102 - runs pytest-bdd's scenarios() in the module
        return module


def collect(file_path: Path, parent: pytest.Collector, project: Project) -> FeatureFile | None:
    """Collect a ``.feature`` file that sits in a level subfolder of a tests folder.

    Args:
        file_path: The file pytest found.
        parent: The collector of its folder.
        project: The project.

    Returns:
        The collector, or ``None`` for other files.
    """
    if file_path.suffix != ".feature":
        return None
    place = project.place(file_path)
    if place is None or place.level is None:
        return None
    node = FeatureFile.from_parent(parent, path=file_path)
    node.project = project
    node.place = place
    return node
