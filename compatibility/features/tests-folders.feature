@adr-0001
Feature: Tests folders

  Scenarios, their step definitions and their fixtures live in a __tests__ folder
  beside the code they cover. Its unit/ or integration/ subfolder sets their level.

  Background:
    Given a project

  Scenario: Scenarios at both levels, with shared fixtures
    Given an empty file "src/shop/__tests__/conftest.py"
    And an empty file "src/shop/__tests__/unit/cart.feature"
    And an empty file "src/shop/__tests__/unit/cart_steps.py"
    And an empty file "src/shop/__tests__/integration/checkout.feature"
    When I run "kanon check"
    Then the output is empty

  Scenario Outline: Files a tests folder cannot hold
    Given an empty file "<file>"
    When I run "kanon check"
    Then the output is:
      """
      <file>: <rule>: <message>
      Found 1 violation.
      """
    And it exits with code 1

    Examples:
      | file                                   | rule                 | message                                                                       |
      | src/shop/__tests__/cart.feature        | scenario-level       | A .feature file goes in __tests__/unit/ or __tests__/integration/, which sets its level. |
      | src/shop/__tests__/e2e/cart.feature    | tests-folder-content | __tests__/e2e/ is not a test level: use __tests__/unit/ or __tests__/integration/.       |
      | src/shop/__tests__/unit/notes.txt      | tests-folder-content | A __tests__ folder holds only .feature files, step definitions and fixtures.             |

  Scenario: A declared entry point must exist
    Given the file "kanon.toml":
      """
      [[entrypoint]]
      name = "Command line"
      path = "src/shop/cli"
      """
    When I run "kanon check"
    Then the output is:
      """
      kanon.toml: entry-point-missing: The entry point "Command line" is declared at src/shop/cli, which is not a folder.
      Found 1 violation.
      """
