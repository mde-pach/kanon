@adr-0007
Feature: Decisions are linked from scenarios only

  A scenario names the decision it implements with an @adr-NNNN tag. Code never
  names a decision.

  Background:
    Given a project
    And the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: superseded by ADR-0002
      date: 2026-12-01
      ---

      # Carts start empty
      """
    And the file "docs/decisions/0002-carts-start-with-a-welcome-gift.md":
      """
      ---
      status: accepted
      date: 2026-12-01
      ---

      # Carts start with a welcome gift
      """

  Scenario: An accepted decision that no scenario shows fails
    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      Feature: Cart
        Scenario: A new cart holds the gift
          Given a new cart
      """
    When I run "kanon check"
    Then the output is:
      """
      docs/decisions/0002-carts-start-with-a-welcome-gift.md: untagged-decision: No scenario is tagged @adr-0002.
      Found 1 violation.
      """
    And it exits with code 1

  Rule: a tag must name a decision in force

    Scenario Outline: Tags are checked against the decisions they name
      Given the file "src/shop/__tests__/unit/cart.feature":
        """
        Feature: Cart
          @adr-0002
          Scenario: A new cart holds the gift
            Given a new cart

          <tag>
          Scenario: Another
            Given a new cart
        """
      When I run "kanon check"
      Then the output is:
        """
        <output>
        """

      Examples: In force
        | tag       | output |
        | @adr-0002 |        |

      Examples: Not in force
        | tag       | output                                                                                                                              |
        | @adr-0001 | src/shop/__tests__/unit/cart.feature:6: superseded-decision-tag: @adr-0001 names a decision that is superseded by ADR-0002.\nFound 1 violation. |
        | @adr-0009 | src/shop/__tests__/unit/cart.feature:6: unknown-decision-tag: @adr-0009 names no recorded decision.\nFound 1 violation.                        |

  Rule: code never names a decision

    Scenario Outline: A decision named in code fails
      Given the file "src/shop/__tests__/unit/cart.feature":
        """
        @adr-0002
        Feature: Cart
          Scenario: A new cart holds the gift
            Given a new cart
        """
      And the file "<file>":
        """
        <line>
        """
      When I run "kanon check"
      Then the output is:
        """
        <file>:1: decision-in-code: Code names the decision ADR-0002: link it from a scenario's tag instead.
        Found 1 violation.
        """

      Examples:
        | file                                     | line                          |
        | src/shop/cart.py                         | # Gifts follow adr-0002.      |
        | src/shop/cart.ts                         | // Gifts follow ADR-0002.     |
        | src/shop/__tests__/unit/cart_steps.py    | # see @adr-0002               |
