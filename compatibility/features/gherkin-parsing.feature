@adr-0010
Feature: Gherkin is parsed by Cucumber's official parsers

  Scenario: A syntax error is reported as the official parser words it
    Given a project
    And the file "src/shop/__tests__/unit/cart.feature":
      """
      Feature: Cart
        Scenario: Prices
          Given the prices:
            | title | price |
            | Dune  |
      """
    When I run "kanon check"
    Then the output is:
      """
      src/shop/__tests__/unit/cart.feature:5: gherkin-syntax: (5:7): inconsistent cell count within the table
      Found 1 violation.
      """

  Scenario: Keywords in another language
    Given a project
    And the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: accepted
      date: 2026-12-01
      ---

      # Carts start empty
      """
    And the file "src/shop/__tests__/unit/panier.feature":
      """
      # language: fr
      Fonctionnalité: Panier
        @adr-0001
        Scénario: Un nouveau panier est vide
          Soit un nouveau panier
      """
    When I run "kanon check"
    Then the output is empty
