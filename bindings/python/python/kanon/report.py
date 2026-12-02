"""The run as Cucumber Messages, and what pytest knows of steps and fixtures, for the pages."""

from __future__ import annotations

import importlib.metadata
import inspect
import json
import time
from dataclasses import dataclass, field
from typing import Any

from kanon.gherkin import parse
from kanon.project import Project
from kanon.steps import DEFINITIONS, StepDefinition


@dataclass
class PickleIndex:
    """Finds the pickle and pickle step that pytest-bdd is running."""

    envelopes: list[dict[str, Any]]
    pickles: dict[tuple[str, int, tuple[str, ...]], dict[str, Any]] = field(default_factory=dict)
    step_lines: dict[str, int] = field(default_factory=dict)

    @classmethod
    def build(cls, project: Project) -> PickleIndex:
        """Parse every feature file in the project with the official parser.

        Args:
            project: The project.

        Returns:
            The index.
        """
        uris = sorted(path for path in project.files if path.endswith(".feature"))
        text = parse(project.root, uris)
        index = cls(envelopes=[json.loads(line) for line in text.splitlines() if line])
        scenarios: dict[str, int] = {}
        rows: dict[str, tuple[str, ...]] = {}
        for envelope in index.envelopes:
            document = envelope.get("gherkinDocument")
            if document and document.get("feature"):
                _walk(document["feature"], scenarios, rows, index.step_lines)
        for envelope in index.envelopes:
            pickle = envelope.get("pickle")
            if pickle:
                ids = pickle["astNodeIds"]
                values = rows.get(ids[1], ()) if len(ids) > 1 else ()
                index.pickles[(pickle["uri"], scenarios.get(ids[0], 0), values)] = pickle
        return index

    def pickle(self, uri: str, line: int, example: dict[str, Any]) -> dict[str, Any] | None:
        """Find a pickle by its file, its scenario's line and its example row.

        Args:
            uri: The feature file, relative to the root.
            line: The scenario's line.
            example: The example row's values, by column.

        Returns:
            The pickle, or ``None``.
        """
        return self.pickles.get((uri, line, tuple(str(value) for value in example.values())))

    def pickle_step(self, pickle: dict[str, Any], line: int) -> dict[str, Any] | None:
        """Find a pickle step by the line of the step it comes from.

        Args:
            pickle: The pickle.
            line: The step's line in the feature file.

        Returns:
            The pickle step, or ``None``.
        """
        for step in pickle["steps"]:
            if self.step_lines.get(step["astNodeIds"][0]) == line:
                return step
        return None


def _walk(node: dict[str, Any], scenarios: dict[str, int], rows: dict[str, tuple[str, ...]], steps: dict[str, int]) -> None:
    for child in node.get("children", []):
        for key in ("background", "scenario"):
            item = child.get(key)
            if not item:
                continue
            for step in item.get("steps", []):
                steps[step["id"]] = step["location"]["line"]
            if key == "scenario":
                scenarios[item["id"]] = item["location"]["line"]
                for examples in item.get("examples", []):
                    for row in examples.get("tableBody", []):
                        rows[row["id"]] = tuple(cell["value"] for cell in row["cells"])
        if child.get("rule"):
            _walk(child["rule"], scenarios, rows, steps)


def _uri(envelope: dict[str, Any]) -> str | None:
    for key in ("source", "gherkinDocument", "pickle"):
        if key in envelope:
            return envelope[key].get("uri")
    if "parseError" in envelope:
        return envelope["parseError"]["source"].get("uri")
    return None


def _timestamp() -> dict[str, int]:
    now = time.time_ns()
    return {"seconds": now // 1_000_000_000, "nanos": now % 1_000_000_000}


@dataclass
class Fixture:
    """A fixture as the pages show it."""

    name: str
    path: str | None
    scope: str
    uses: list[str]
    doc: str | None
    library: str | None
    library_docs: str | None


def _library(module_name: str) -> tuple[str | None, str | None]:
    top = module_name.split(".")[0]
    distributions = importlib.metadata.packages_distributions().get(top, [top])
    name = distributions[0] if distributions else top
    try:
        metadata = importlib.metadata.metadata(name)
    except importlib.metadata.PackageNotFoundError:
        return name, None
    urls = {}
    for entry in metadata.get_all("Project-URL") or []:
        label, _, url = entry.partition(",")
        urls[label.strip().lower()] = url.strip()
    for label in ("documentation", "docs", "homepage"):
        if label in urls:
            return name, urls[label]
    return name, metadata.get("Home-page")


class Report:
    """Collects the run while pytest runs."""

    def __init__(self, project: Project) -> None:
        self.project = project
        self.index = PickleIndex.build(project)
        self.used: dict[str, StepDefinition] = {}
        self.test_cases: dict[str, dict[str, Any]] = {}
        self.finished: list[dict[str, Any]] = []
        self.fixtures: dict[str, Fixture] = {}
        # The feature files this session collected or ran: the report covers only those.
        self.uris: set[str] = set()

    def definition(self, function: Any) -> StepDefinition | None:
        """Find Kanon's record of a step function.

        Args:
            function: The function pytest-bdd calls.

        Returns:
            The definition, or ``None`` for a step not defined with Kanon's decorators.
        """
        for definition in DEFINITIONS:
            if definition.function is function:
                return definition
        return None

    def step(self, pickle: dict[str, Any], step: Any, function: Any, status: str) -> None:
        """Record a step's outcome.

        Args:
            pickle: The pickle being run.
            step: pytest-bdd's step.
            function: The step function, or ``None`` when no definition was found.
            status: A Cucumber TestStepResult status.
        """
        pickle_step = self.index.pickle_step(pickle, step.line_number)
        if pickle_step is None:
            return
        case = self.test_cases.setdefault(
            pickle["id"], {"id": f"test-case-{pickle['id']}", "pickleId": pickle["id"], "testSteps": []}
        )
        test_step: dict[str, Any] = {"id": f"test-step-{pickle_step['id']}", "pickleStepId": pickle_step["id"]}
        definition = self.definition(function) if function is not None else None
        if definition is not None:
            self.used[definition.id] = definition
            test_step["stepDefinitionIds"] = [definition.id]
            arguments = definition.match(pickle_step["text"]) or []
            test_step["stepMatchArgumentsLists"] = [
                {
                    "stepMatchArguments": [
                        {
                            "group": {"start": argument.group.start, "value": argument.group.value, "children": []},
                            "parameterTypeName": argument.parameter_type.name,
                        }
                        for argument in arguments
                    ]
                }
            ]
        case["testSteps"].append(test_step)
        self.finished.append(
            {
                "testCaseStartedId": f"started-{pickle['id']}",
                "testStepId": test_step["id"],
                "testStepResult": {"status": status, "duration": {"seconds": 0, "nanos": 0}},
                "timestamp": _timestamp(),
            }
        )

    def fixture(self, request: Any, name: str) -> None:
        """Record a fixture a step uses, and the fixtures it depends on.

        Args:
            request: pytest's request for the running test.
            name: The fixture's name.
        """
        if name in self.fixtures or name == "request":
            return
        definitions = request._fixturemanager.getfixturedefs(name, request.node)  # noqa: SLF001
        if not definitions:
            return
        definition = definitions[-1]
        function = definition.func
        source = inspect.getsourcefile(function)
        relative = self.project.relative(source) if source else None
        if relative not in self.project.files:
            relative = None  # a library, even when installed inside the project folder
        library, docs = (None, None) if relative else _library(function.__module__)
        uses = [argument for argument in definition.argnames if argument != "request"]
        self.fixtures[name] = Fixture(
            name=name,
            path=relative,
            scope=definition.scope,
            uses=uses,
            doc=inspect.getdoc(function) if relative else None,
            library=library,
            library_docs=docs,
        )
        if relative:
            for dependency in uses:
                self.fixture(request, dependency)

    def json(self, success: bool) -> str:
        """Build the run report the core reads.

        Args:
            success: Whether the whole run passed.

        Returns:
            The report as JSON.
        """
        envelopes = [envelope for envelope in self.index.envelopes if _uri(envelope) in self.uris]
        for definition in self.used.values():
            uri = self.project.relative(definition.file)
            envelopes.append(
                {
                    "stepDefinition": {
                        "id": definition.id,
                        "pattern": {"source": definition.expression, "type": "CUCUMBER_EXPRESSION"},
                        "sourceReference": {"uri": uri, "location": {"line": definition.line}},
                    }
                }
            )
        for case in self.test_cases.values():
            envelopes.append({"testCase": case})
            envelopes.append(
                {
                    "testCaseStarted": {
                        "attempt": 0,
                        "id": f"started-{case['pickleId']}",
                        "testCaseId": case["id"],
                        "timestamp": _timestamp(),
                    }
                }
            )
        envelopes.extend({"testStepFinished": finished} for finished in self.finished)
        envelopes.append({"testRunFinished": {"success": success, "timestamp": _timestamp()}})
        steps = [
            {
                "step_definition_id": definition.id,
                "keyword": definition.keyword,
                "fixtures": definition.fixtures,
                "doc": definition.doc,
            }
            for definition in self.used.values()
        ]
        fixtures = [fixture.__dict__ for fixture in self.fixtures.values()]
        messages = "\n".join(json.dumps(envelope, separators=(",", ":")) for envelope in envelopes)
        return json.dumps({"messages": messages, "steps": steps, "fixtures": fixtures})

