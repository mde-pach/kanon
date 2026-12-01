"""Step definitions for the shared features in ``compatibility/features``, for Python.

Sample projects are written to a temporary folder. ``kanon`` runs in this process; the sample
project's own tests run in a separate pytest process.
"""

from __future__ import annotations

import contextlib
import io
import os
import re
import shlex
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

import pytest

from kanon import given, then, when
from kanon.__main__ import main
from kanon.steps import _parameter_count


@dataclass
class Sample:
    """A sample project and what was last run in it."""

    root: Path
    code: int = 0
    output: str = ""
    log: Path = field(init=False)
    step_files: int = 0

    def __post_init__(self) -> None:
        self.log = self.root.parent / "steps.log"

    def write(self, path: str, text: str) -> None:
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def package(self, folder: str) -> str:
        parts = Path(folder).relative_to("src").parts
        return ".".join(parts)

    def ensure_packages(self, folder: str) -> None:
        current = self.root / "src"
        for part in Path(folder).relative_to("src").parts:
            current = current / part
            init = current / "__init__.py"
            if not init.exists():
                init.parent.mkdir(parents=True, exist_ok=True)
                init.write_text("", encoding="utf-8")


@pytest.fixture
def sample(tmp_path: Path) -> Sample:
    """An empty sample project folder."""
    root = tmp_path / "project"
    root.mkdir()
    return Sample(root)


def pytest_bdd_apply_tag(tag: str, function: object) -> bool | None:
    """Skip scenarios meant for the TypeScript packages only."""
    if tag == "typescript":
        pytest.mark.skip(reason="TypeScript only")(function)
        return True
    if tag == "python" or tag.startswith("adr-"):
        return True
    return None


@given("a project")
def _(sample: Sample) -> None:
    sample.write("kanon.toml", "")


@given("the file {string}:")
def _(path: str, docstring: str, sample: Sample) -> None:
    sample.write(path, docstring + "\n")


@given("an empty file {string}")
def _(path: str, sample: Sample) -> None:
    sample.write(path, "")


@given("the file {string} is removed")
def _(path: str, sample: Sample) -> None:
    (sample.root / path).unlink()


def _run(command: str, sample: Sample) -> None:
    arguments = shlex.split(command)
    assert arguments[0] == "kanon"
    stdout, stderr = io.StringIO(), io.StringIO()
    previous = os.getcwd()
    os.chdir(sample.root)
    try:
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            sample.code = main(arguments[1:])
    finally:
        os.chdir(previous)
    sample.output = stdout.getvalue() + stderr.getvalue()


@given("I ran {string}")
def _(command: str, sample: Sample) -> None:
    _run(command, sample)


@when("I run {string}")
def _(command: str, sample: Sample) -> None:
    _run(command, sample)


@then("the output is:")
def _(docstring: str, sample: Sample) -> None:
    assert sample.output.rstrip("\n") == docstring.rstrip("\n")


@then("the output is empty")
def _(sample: Sample) -> None:
    assert sample.output == ""


@then("it exits with code {int}")
def _(code: int, sample: Sample) -> None:
    assert sample.code == code


@then("the file {string} is:")
def _(path: str, docstring: str, sample: Sample) -> None:
    assert (sample.root / path).read_text(encoding="utf-8").rstrip("\n") == docstring.rstrip("\n")


# Running the sample project's own tests.

LOGGING = '''import json
import os

from kanon import given, then, when


def _log(keyword, expression, values):
    with open(os.environ["KANON_STEP_LOG"], "a", encoding="utf-8") as log:
        log.write(f"{keyword} {expression} {json.dumps(values, separators=(',', ':'))}\\n")
'''


def _steps_file(sample: Sample, folder: str) -> Path:
    sample.step_files += 1
    return sample.root / folder / f"steps_{sample.step_files}.py"


@given("step definitions in {string}:")
def _(folder: str, datatable: list[list[str]], sample: Sample) -> None:
    lines = [LOGGING]
    for index, (keyword, expression) in enumerate(datatable[1:]):
        names = [f"value_{n}" for n in range(_parameter_count(expression))]
        parameters = ", ".join([*names, "datatable=None", "docstring=None"])
        lines.append(
            f"\n@{keyword.lower()}({expression!r})\n"
            f"def step_{index}({parameters}):\n"
            f"    values = [{', '.join(names)}]\n"
            "    values += [argument for argument in (datatable, docstring) if argument is not None]\n"
            f"    _log({keyword!r}, {expression!r}, values)\n"
        )
    path = _steps_file(sample, folder)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(lines), encoding="utf-8")


@given("a step definition {string} in {string} that connects to {string}")
def _(expression: str, folder: str, host: str, sample: Sample) -> None:
    _steps_file(sample, folder).parent.mkdir(parents=True, exist_ok=True)
    sample.write(
        f"{folder}/steps_{sample.step_files}.py",
        "import socket\n\nfrom kanon import when\n\n\n"
        f"@when({expression!r})\n"
        "def _():\n"
        f"    with socket.create_connection(({host!r}, 80), timeout=1):\n"
        "        pass\n",
    )


@given("a step definition {string} in {string} that connects to a local server")
def _(expression: str, folder: str, sample: Sample) -> None:
    _steps_file(sample, folder)
    sample.write(
        f"{folder}/steps_{sample.step_files}.py",
        "import socket\n\nfrom kanon import when\n\n\n"
        f"@when({expression!r})\n"
        "def _():\n"
        "    with socket.socket() as server:\n"
        '        server.bind(("127.0.0.1", 0))\n'
        "        server.listen()\n"
        '        with socket.create_connection(("127.0.0.1", server.getsockname()[1]), timeout=1):\n'
        "            pass\n",
    )


@given("code in {string} that calls code in {string}")
def _(caller: str, callee: str, sample: Sample) -> None:
    sample.ensure_packages(callee)
    sample.write(f"{callee}/rates.py", "def rate():\n    return 2\n")
    sample.write(
        f"{caller}/cart.py",
        f"from {sample.package(callee)} import rates\n\n\ndef price(count):\n    return count * rates.rate()\n",
    )


@given("a step definition {string} in {string} that calls the code in {string}")
def _(expression: str, folder: str, code: str, sample: Sample) -> None:
    _steps_file(sample, folder)
    sample.write(
        f"{folder}/steps_{sample.step_files}.py",
        f"from kanon import when\nfrom {sample.package(code)} import cart\n\n\n"
        f"@when({expression!r})\n"
        "def _():\n"
        "    assert cart.price(2) == 4\n",
    )


@given("a step definition {string} in {string} that calls the code in {string} with {string} replaced")
def _(expression: str, folder: str, code: str, replaced: str, sample: Sample) -> None:
    _steps_file(sample, folder)
    sample.write(
        f"{folder}/steps_{sample.step_files}.py",
        "from unittest import mock\n\n"
        f"from kanon import when\nfrom {sample.package(code)} import cart\n\n\n"
        f"@when({expression!r})\n"
        "def _():\n"
        '    with mock.patch.object(cart, "rates", mock.Mock(rate=lambda: 3)):\n'
        "        assert cart.price(2) == 6\n",
    )


def _test_run(sample: Sample, *options: str) -> None:
    sample.log.write_text("", encoding="utf-8")
    environment = {**os.environ, "KANON_STEP_LOG": str(sample.log)}
    completed = subprocess.run(
        [sys.executable, "-m", "pytest", "-p", "no:cacheprovider", "-q", *options],
        cwd=sample.root,
        env=environment,
        capture_output=True,
        text=True,
        check=False,
    )
    sample.code = completed.returncode
    sample.output = completed.stdout + completed.stderr


@when("the tests run")
def _(sample: Sample) -> None:
    _test_run(sample)


@when("the tests run and pages are written")
def _(sample: Sample) -> None:
    _test_run(sample, "--kanon-pages")


def _count(sample: Sample, outcome: str) -> int:
    found = re.search(rf"(\d+) {outcome}", sample.output.splitlines()[-1] if sample.output else "")
    return int(found.group(1)) if found else 0


@then("{int} scenario(s) pass(es)")
def _(count: int, sample: Sample) -> None:
    assert (_count(sample, "passed"), _count(sample, "failed")) == (count, 0), sample.output


@then("{int} scenario(s) fail(s)")
def _(count: int, sample: Sample) -> None:
    assert _count(sample, "failed") == count, sample.output


@then("{int} scenario(s) fail(s) because an outgoing connection was blocked")
def _(count: int, sample: Sample) -> None:
    assert _count(sample, "failed") == count, sample.output
    assert "SocketConnectBlockedError" in sample.output or "SocketBlockedError" in sample.output, sample.output


@then("{int} scenario(s) fail(s) because it ran code from {string}")
def _(count: int, folder: str, sample: Sample) -> None:
    assert _count(sample, "failed") == count, sample.output
    assert f"A unit scenario ran code from another folder: {folder}/" in sample.output, sample.output


@then("the steps ran:")
def _(docstring: str, sample: Sample) -> None:
    assert sample.log.read_text(encoding="utf-8").rstrip("\n") == docstring.rstrip("\n")


def _page(sample: Sample, page: str) -> str:
    return (sample.root / "docs/generated" / page).read_text(encoding="utf-8")


@then("the page {string} holds:")
def _(page: str, docstring: str, sample: Sample) -> None:
    text = _page(sample, page)
    assert docstring in text, text


@then("the page {string} is:")
def _(page: str, docstring: str, sample: Sample) -> None:
    assert _page(sample, page).rstrip("\n") == docstring.rstrip("\n")


@then("no pages are written")
def _(sample: Sample) -> None:
    assert not (sample.root / "docs/generated").exists(), sample.output

