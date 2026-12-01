Feature: Packages

  @adr-0008
  Scenario: One core checks Python and TypeScript alike
    Given a project
    And the file "src/shop/__tests__/unit/cart_steps.py":
      """
      # adr-0001
      """
    And the file "src/web/__tests__/unit/cart.steps.ts":
      """
      // adr-0001
      """
    When I run "kanon check"
    Then the output is:
      """
      src/shop/__tests__/unit/cart_steps.py:1: decision-in-code: Code names the decision ADR-0001: link it from a scenario's tag instead.
      src/web/__tests__/unit/cart.steps.ts:1: decision-in-code: Code names the decision ADR-0001: link it from a scenario's tag instead.
      Found 2 violations.
      """

  @adr-0009
  Scenario: The kanon command comes with the package
    When I run "kanon --version"
    Then the output is:
      """
      kanon 0.1.0
      """
