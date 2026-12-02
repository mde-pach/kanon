@adr-0005
Feature: Pages come only from a passing run

  Background:
    Given a project
    And the file "docs/decisions/0001-carts-start-empty.md":
      """
      ---
      status: accepted
      date: 2026-12-01
      ---

      # Carts start empty

      ## Context and Problem Statement

      What does a new cart hold?

      ## Considered Options

      * Nothing

      ## Decision Outcome

      Chosen option: "Nothing", because a customer adds what they want.
      """
    And step definitions in "src/shop/__tests__/unit":
      | keyword | expression                 |
      | Given   | a new cart                 |
      | Then    | the cart holds {int} items |

  Scenario: A passing run writes the pages
    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        Scenario: A new cart is empty
          Given a new cart
          Then the cart holds 0 items
      """
    When the tests run and pages are written
    Then 1 scenario passes
    And the page "src/shop/index.md" holds:
      """
      ## Cart {: #cart }

      unit · `cart.feature` · [ADR-0001](../../docs/decisions/0001-carts-start-empty.md)
      {: .kanon-meta }

      <h3 id="a-new-cart-is-empty">A new cart is empty</h3>

      - **Given** [a new cart](#step-a-new-cart)
      - **Then** [the cart holds **0** items](#step-the-cart-holds-int-items)
      """
    And the page "docs/decisions/index.md" is:
      """
      # Decisions

      ## [0001 Carts start empty](0001-carts-start-empty.md) {: #adr-0001 }

      Accepted · 2026-12-01
      {: .kanon-meta }

      Chosen option: "Nothing", because a customer adds what they want.

      """
    And the page "docs/decisions/0001-carts-start-empty.md" holds:
      """
      ## Scenarios tagged @adr-0001 {: #tagged }

      <h3><a href="../../../src/shop/">shop</a></h3>

      - [A new cart is empty](../../src/shop/index.md#a-new-cart-is-empty) · unit
      """

  Scenario: A failing run writes no pages
    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        Scenario: A new cart is empty
          Given a new cart
          Then the cart is gone
      """
    When the tests run and pages are written
    Then 1 scenario fails
    And no pages are written
