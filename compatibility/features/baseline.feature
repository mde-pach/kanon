Feature: Baseline

  An existing project starts with a recorded baseline of today's violations. The
  baseline may shrink but never grow.

  Background:
    Given a project
    And an empty file "src/shop/__tests__/cart.feature"
    And an empty file "src/shop/__tests__/order.feature"

  Scenario: Recorded violations no longer fail
    When I run "kanon baseline"
    Then the output is:
      """
      Recorded 2 violations in .kanon-baseline.json.
      """
    And the file ".kanon-baseline.json" is:
      """
      {
        "entries": [
          {
            "rule": "scenario-level",
            "path": "src/shop/__tests__/cart.feature",
            "count": 1
          },
          {
            "rule": "scenario-level",
            "path": "src/shop/__tests__/order.feature",
            "count": 1
          }
        ]
      }
      """
    When I run "kanon check"
    Then the output is empty
    And it exits with code 0

  Scenario: A new violation fails
    Given I ran "kanon baseline"
    And an empty file "src/shop/__tests__/invoice.feature"
    When I run "kanon check"
    Then the output is:
      """
      src/shop/__tests__/invoice.feature: scenario-level: A .feature file goes in __tests__/unit/ or __tests__/integration/, which sets its level.
      Found 1 violation.
      """

  Scenario: A fixed violation leaves the baseline
    Given I ran "kanon baseline"
    And the file "src/shop/__tests__/order.feature" is removed
    When I run "kanon check"
    Then the output is empty
    And the file ".kanon-baseline.json" is:
      """
      {
        "entries": [
          {
            "rule": "scenario-level",
            "path": "src/shop/__tests__/cart.feature",
            "count": 1
          }
        ]
      }
      """

  Scenario: Running baseline again never adds a violation
    Given I ran "kanon baseline"
    And an empty file "src/shop/__tests__/invoice.feature"
    When I run "kanon baseline"
    Then the output is:
      """
      Recorded 2 violations in .kanon-baseline.json.
      """
