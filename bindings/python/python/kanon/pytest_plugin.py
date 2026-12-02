"""The pytest plugin, registered through the ``pytest11`` entry point.

In a project with a ``kanon.toml``, it:

- collects every ``.feature`` file in a tests folder's level subfolder, through pytest-bdd;
- blocks network: unit scenarios open no connection, other tests connect only to local hosts;
- fails a unit scenario that runs code from another folder;
- fails a step that two definitions match;
- with ``--kanon-pages``, writes the documentation pages after a run in which every scenario passed.
"""

from __future__ import annotations

import sys
from collections.abc import Generator
from pathlib import Path
from typing import Any

import pytest
import pytest_socket

from kanon import _kanon, collection, isolation
from kanon.isolation import UnitIsolationError
from kanon.project import Project, load
from kanon.report import Report
from kanon.steps import DEFINITIONS

STATE = pytest.StashKey["State"]()
PICKLE = pytest.StashKey[dict]()


class AmbiguousStepError(Exception):
    """Two step definitions match the same step."""


class State:
    """What the plugin keeps for one pytest session."""

    def __init__(self, project: Project, pages: bool) -> None:
        self.project = project
        self.pages = pages
        self.report = Report(project) if pages else None
        self.recorder = isolation.Recorder(project)
        self.message: str | None = None


def pytest_addoption(parser: pytest.Parser) -> None:
    """Add Kanon's option.

    Args:
        parser: pytest's option parser.
    """
    parser.getgroup("kanon").addoption(
        "--kanon-pages",
        action="store_true",
        help="Write the documentation pages after a run in which every scenario passed.",
    )


def pytest_configure(config: pytest.Config) -> None:
    """Start Kanon in a project that has a ``kanon.toml``.

    Args:
        config: pytest's configuration.
    """
    project = load(str(config.rootpath))
    if project is None:
        return
    source = str(project.root / project.source)
    if source not in sys.path:
        sys.path.insert(0, source)
    config.stash[STATE] = State(project, bool(config.getoption("--kanon-pages")))


def _state(config: pytest.Config) -> State | None:
    return config.stash.get(STATE, None)


def pytest_collect_file(file_path: Path, parent: pytest.Collector) -> pytest.Collector | None:
    """Collect ``.feature`` files.

    Args:
        file_path: A file pytest found.
        parent: Its folder's collector.

    Returns:
        A collector for a feature file, or ``None``.
    """
    state = _state(parent.config)
    if state is None:
        return None
    node = collection.collect(file_path, parent, state.project)
    if node is not None and state.report is not None:
        state.report.uris.add(state.project.relative(file_path) or "")
    return node


@pytest.hookimpl(tryfirst=True)
def pytest_bdd_apply_tag(tag: str, function: Any) -> bool | None:
    """Keep ``@adr-NNNN`` tags out of pytest's markers: they link to decisions, not tests.

    Args:
        tag: The tag, without ``@``.
        function: The scenario's test function.

    Returns:
        ``True`` for a decision tag, so pytest-bdd adds no marker.
    """
    del function
    return True if tag.startswith("adr-") else None


def _feature(item: pytest.Item) -> collection.FeatureFile | None:
    return item.getparent(collection.FeatureFile)


def pytest_bdd_before_scenario(request: pytest.FixtureRequest, feature: Any, scenario: Any) -> None:
    """Find the pickle the scenario runs.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
    """
    state = _state(request.config)
    if state is None or state.report is None:
        return
    uri = state.project.relative(feature.filename)
    state.report.uris.add(uri or "")
    callspec = getattr(request.node, "callspec", None)
    example = callspec.params.get("_pytest_bdd_example", {}) if callspec else {}
    pickle = state.report.index.pickle(uri or "", scenario.line_number, example)
    if pickle is not None:
        request.node.stash[PICKLE] = pickle


def pytest_bdd_before_step(request: pytest.FixtureRequest, feature: Any, scenario: Any, step: Any, step_func: Any) -> None:
    """Fail a step that more than one definition matches.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
        step: pytest-bdd's step.
        step_func: The step function pytest-bdd chose.

    Raises:
        AmbiguousStepError: When more than one definition matches the step.
    """
    del feature, scenario, step_func
    node = _feature(request.node)
    if node is None:
        return
    visible = {str(path.resolve()) for path in getattr(node, "step_files", [])}
    feature_folder = node.path.parent.resolve()
    matching = [
        definition
        for definition in DEFINITIONS
        if definition.keyword.lower() == step.type
        and (
            definition.file in visible
            or (Path(definition.file).name == "conftest.py" and feature_folder.is_relative_to(Path(definition.file).parent))
        )
        and definition.match(step.name) is not None
    ]
    if len(matching) > 1:
        places = ", ".join(f"{node.project.relative(d.file)}:{d.line}" for d in matching)
        raise AmbiguousStepError(f'"{step.keyword} {step.name}" matches {len(matching)} step definitions: {places}')


def pytest_bdd_before_step_call(
    request: pytest.FixtureRequest, feature: Any, scenario: Any, step: Any, step_func: Any, step_func_args: Any
) -> None:
    """Record the fixtures a step uses, for the pages.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
        step: pytest-bdd's step.
        step_func: The step function.
        step_func_args: Its arguments.
    """
    del feature, scenario, step, step_func_args
    state = _state(request.config)
    if state is None or state.report is None:
        return
    definition = state.report.definition(step_func)
    for name in definition.fixtures if definition else []:
        state.report.fixture(request, name)


def _record(request: pytest.FixtureRequest, step: Any, function: Any, status: str) -> None:
    state = _state(request.config)
    pickle = request.node.stash.get(PICKLE, None)
    if state is not None and state.report is not None and pickle is not None:
        state.report.step(pickle, step, function, status)


def pytest_bdd_after_step(
    request: pytest.FixtureRequest, feature: Any, scenario: Any, step: Any, step_func: Any, step_func_args: Any
) -> None:
    """Record a passed step.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
        step: pytest-bdd's step.
        step_func: The step function.
        step_func_args: Its arguments.
    """
    del feature, scenario, step_func_args
    _record(request, step, step_func, "PASSED")


def pytest_bdd_step_error(
    request: pytest.FixtureRequest,
    feature: Any,
    scenario: Any,
    step: Any,
    step_func: Any,
    step_func_args: Any,
    exception: Exception,
) -> None:
    """Record a failed step.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
        step: pytest-bdd's step.
        step_func: The step function.
        step_func_args: Its arguments.
        exception: What it raised.
    """
    del feature, scenario, step_func_args, exception
    _record(request, step, step_func, "FAILED")


def pytest_bdd_step_func_lookup_error(
    request: pytest.FixtureRequest, feature: Any, scenario: Any, step: Any, exception: Exception
) -> None:
    """Record a step with no definition.

    Args:
        request: pytest's request.
        feature: pytest-bdd's feature.
        scenario: pytest-bdd's scenario.
        step: pytest-bdd's step.
        exception: What pytest-bdd raised.
    """
    del feature, scenario, exception
    _record(request, step, None, "UNDEFINED")


def _level(item: pytest.Item) -> tuple[str | None, str | None]:
    node = _feature(item)
    if node is None:
        return None, None
    return node.place.level, node.place.owner


@pytest.hookimpl(trylast=True)
def pytest_runtest_setup(item: pytest.Item) -> None:
    """Block network for the test: unit scenarios entirely, other tests outside local hosts.

    Args:
        item: The test.
    """
    state = _state(item.config)
    if state is None:
        return
    level, _ = _level(item)
    if level == "unit":
        pytest_socket.disable_socket(allow_unix_socket=True)
    else:
        pytest_socket.socket_allow_hosts(list(state.project.local_hosts), allow_unix_socket=True)


@pytest.hookimpl(wrapper=True)
def pytest_runtest_call(item: pytest.Item) -> Generator[None, Any, Any]:
    """Fail a unit scenario that ran code from another folder.

    This is a hook wrapper: it runs the test, then checks the files it ran.

    Args:
        item: The test.

    Returns:
        What pytest's own call hook returned.

    Raises:
        UnitIsolationError: When the scenario ran another folder's code.
    """
    state = _state(item.config)
    level, owner = _level(item)
    if state is None or level != "unit" or owner is None:
        result = yield
        return result
    state.recorder.start(item.nodeid)
    try:
        result = yield
    finally:
        files = state.recorder.stop(item.nodeid, owner)
    if files:
        raise UnitIsolationError(isolation.message(files))
    return result


def pytest_sessionfinish(session: pytest.Session, exitstatus: int) -> None:
    """Write the pages after a passing run, when asked.

    Args:
        session: The pytest session.
        exitstatus: The run's exit status.
    """
    state = _state(session.config)
    if state is None:
        return
    state.recorder.close()
    if state.report is None:
        return
    try:
        output = _kanon.write_pages(str(state.project.root), state.report.json(exitstatus == 0))
    except ValueError as error:
        state.message = f"kanon: {error}"
    else:
        state.message = f"kanon: pages written to {state.project.relative(output)}"


def pytest_terminal_summary(terminalreporter: Any, exitstatus: int, config: pytest.Config) -> None:
    """Say whether the pages were written.

    Args:
        terminalreporter: pytest's terminal reporter.
        exitstatus: The run's exit status.
        config: pytest's configuration.
    """
    del exitstatus
    state = _state(config)
    if state is not None and state.message:
        terminalreporter.write_line(state.message)
