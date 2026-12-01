@python
@adr-0006
Feature: Python doc comments are optional, checked when present

  Background:
    Given a project

  Scenario: A Python docstring that names a missing argument fails
    Given the file "pyproject.toml":
      """
      [tool.pydoclint]
      style = "google"
      """
    And the file "src/shop/cart.py":
      """
      def total(prices: list[int]) -> int:
          \"\"\"Add up the prices.

          Args:
              amounts: The prices to add.

          Returns:
              The sum.
          \"\"\"
          return sum(prices)


      def count(items: list[str]) -> int:
          return len(items)
      """
    When I run "kanon check"
    Then the output is:
      """
      src/shop/cart.py:1: doc-comment: DOC103: Function `total`: Docstring arguments are different from function arguments. (Or could be other formatting issues: https://jsh9.github.io/pydoclint/violation_codes.html#notes-on-doc103 ). Arguments in the function signature but not in the docstring: [prices: list[int]]. Arguments in the docstring but not in the function signature: [amounts: ].
      Found 1 violation.
      """
