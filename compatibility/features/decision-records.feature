@adr-0002
Feature: Decision records

  A recorded decision is accepted. Its status changes only once, to superseded,
  when a newer record replaces it.

  Background:
    Given a project
    And the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        Scenario: A new cart is empty
          Given a new cart
      """

  Scenario: An accepted record with a scenario passes
    Given the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: accepted
      date: 2026-12-01
      ---

      # Carts start empty
      """
    When I run "kanon check"
    Then the output is empty
    And it exits with code 0

  Scenario Outline: Only accepted and superseded are allowed
    Given the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: <status>
      date: 2026-12-01
      ---

      # Carts start empty
      """
    When I run "kanon check"
    Then the output is:
      """
      <output>
      """

    Examples: Statuses MADR offers that Kanon refuses
      | status     | output                                                                                                                                                                                        |
      | proposed   | docs/decisions/0001-carts-start-empty.md:2: decision-record: The status "proposed" is not allowed: use accepted, or superseded by ADR-NNNN.\nsrc/shop/__tests__/unit/cart.feature:1: unknown-decision-tag: @adr-0001 names no recorded decision.\nFound 2 violations.   |
      | deprecated | docs/decisions/0001-carts-start-empty.md:2: decision-record: The status "deprecated" is not allowed: use accepted, or superseded by ADR-NNNN.\nsrc/shop/__tests__/unit/cart.feature:1: unknown-decision-tag: @adr-0001 names no recorded decision.\nFound 2 violations. |

  Scenario: A superseded record names the record that replaces it
    Given the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: superseded by ADR-0002
      date: 2026-12-01
      ---

      # Carts start empty
      """
    When I run "kanon check"
    Then the output is:
      """
      docs/decisions/0001-carts-start-empty.md:2: decision-record: The status names ADR-0002, which is not another recorded decision.
      src/shop/__tests__/unit/cart.feature:1: superseded-decision-tag: @adr-0001 names a decision that is superseded by ADR-0002.
      Found 2 violations.
      """
    And it exits with code 1

  Scenario: A record needs a date
    Given the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: accepted
      ---

      # Carts start empty
      """
    When I run "kanon check"
    Then the output is:
      """
      docs/decisions/0001-carts-start-empty.md:1: decision-record: The front matter has no date.
      src/shop/__tests__/unit/cart.feature:1: unknown-decision-tag: @adr-0001 names no recorded decision.
      Found 2 violations.
      """

  @adr-0013
  Scenario: Records in the folder the configuration names
    Given the file "kanon.toml":
      """
      decisions = "spec/decisions"
      """
    And the file "spec/decisions/0001-carts-start-empty.md":
      """
      ---
      status: accepted
      date: 2026-12-01
      ---

      # Carts start empty
      """
    When I run "kanon check"
    Then the output is empty
