"""Step definitions written with Cucumber Expressions, for pytest-bdd.

``given``, ``when`` and ``then`` take a Cucumber Expression. The values it matches are passed
to the step function's first parameters, in order, as Cucumber does in every language. The
remaining parameters are pytest fixtures; ``datatable`` and ``docstring`` are pytest-bdd's.
"""

from __future__ import annotations

import inspect
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, TypeVar

import pytest_bdd
from cucumber_expressions.expression import CucumberExpression
from cucumber_expressions.parameter_type_registry import ParameterTypeRegistry
from pytest_bdd.parsers import StepParser

F = TypeVar("F", bound=Callable[..., Any])

PARAMETER_TYPES = ParameterTypeRegistry()
SPECIAL_ARGUMENTS = ("datatable", "docstring")


@dataclass
class StepDefinition:
    """A step definition as Kanon records it, for Cucumber Messages and the pages."""

    id: str
    keyword: str
    expression: str
    file: str
    line: int
    fixtures: list[str]
    doc: str | None
    function: Callable[..., Any] = field(repr=False)

    def match(self, text: str) -> list[Any] | None:
        """Match a step's text against the expression.

        Args:
            text: The step text.

        Returns:
            The matched arguments, or ``None`` when the text does not match.
        """
        return CucumberExpression(self.expression, PARAMETER_TYPES).match(text)


DEFINITIONS: list[StepDefinition] = []


class CucumberExpressionParser(StepParser):
    """A pytest-bdd step parser for Cucumber Expressions."""

    def __init__(self, expression: str, names: list[str]) -> None:
        super().__init__(expression)
        self.expression = CucumberExpression(expression, PARAMETER_TYPES)
        self.names = names

    def parse_arguments(self, name: str) -> dict[str, Any] | None:
        """Return the matched values, named after the step function's parameters.

        Args:
            name: The step text.

        Returns:
            The values keyed by parameter name, or ``None`` when the text does not match.
        """
        arguments = self.expression.match(name)
        if arguments is None:
            return None
        return {key: argument.value for key, argument in zip(self.names, arguments, strict=False)}

    def is_matching(self, name: str) -> bool:
        """Tell whether the step text matches the expression.

        Args:
            name: The step text.

        Returns:
            Whether it matches.
        """
        return self.expression.match(name) is not None


def _parameter_count(expression: str) -> int:
    return len(CucumberExpression(expression, PARAMETER_TYPES).tree_regexp.group_builder.children)


def _define(keyword: str, expression: str, target_fixture: str | None) -> Callable[[F], F]:
    def decorator(function: F) -> F:
        parameters = [
            name
            for name, parameter in inspect.signature(function).parameters.items()
            if parameter.kind in (parameter.POSITIONAL_ONLY, parameter.POSITIONAL_OR_KEYWORD)
        ]
        count = _parameter_count(expression)
        values = [name for name in parameters if name not in SPECIAL_ARGUMENTS][:count]
        DEFINITIONS.append(
            StepDefinition(
                id=f"step-definition-{len(DEFINITIONS)}",
                keyword=keyword,
                expression=expression,
                file=str(Path(inspect.getsourcefile(function) or "").resolve()),
                line=inspect.getsourcelines(function)[1],
                fixtures=[name for name in parameters if name not in values and name not in SPECIAL_ARGUMENTS],
                doc=inspect.getdoc(function),
                function=function,
            )
        )
        register = getattr(pytest_bdd, keyword.lower())
        parser = CucumberExpressionParser(expression, values)
        return register(parser, target_fixture=target_fixture, stacklevel=2)(function)

    return decorator


def given(expression: str, target_fixture: str | None = None) -> Callable[[F], F]:
    """Define a Given step.

    Args:
        expression: A Cucumber Expression.
        target_fixture: A fixture the step's return value replaces, as in pytest-bdd.

    Returns:
        The decorator.
    """
    return _define("Given", expression, target_fixture)


def when(expression: str, target_fixture: str | None = None) -> Callable[[F], F]:
    """Define a When step.

    Args:
        expression: A Cucumber Expression.
        target_fixture: A fixture the step's return value replaces, as in pytest-bdd.

    Returns:
        The decorator.
    """
    return _define("When", expression, target_fixture)


def then(expression: str, target_fixture: str | None = None) -> Callable[[F], F]:
    """Define a Then step.

    Args:
        expression: A Cucumber Expression.
        target_fixture: A fixture the step's return value replaces, as in pytest-bdd.

    Returns:
        The decorator.
    """
    return _define("Then", expression, target_fixture)
