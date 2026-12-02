@adr-0005
Feature: Pages come only from a passing run

  After a run in which every scenario passed, Kanon writes the documentation model to
  .kanon/pages.json. Each package renders it with the documentation tool of its language.
  In this feature a step's matched values are written in brackets.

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
      * A welcome gift

      ## Decision Outcome

      Chosen option: "Nothing", because a customer adds what they want.
      """
    And step definitions in "src/shop/__tests__/unit":
      | keyword | expression                 |
      | Given   | a new cart                 |
      | Then    | the cart holds {int} items |
      | Then    | the receipt reads:         |

  Scenario: A passing run writes the pages
    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        A cart holds what a customer picked.

        Scenario: A new cart is empty
          Given a new cart
          Then the cart holds 0 items
          And the receipt reads:
            ```
            Nothing yet
            ```
      """
    When the tests run and pages are written
    Then 1 scenario passes
    And the page "src/shop/index" shows the scenario "A new cart is empty":
      """
      Given a new cart
      Then the cart holds [0] items
      And the receipt reads:
          Nothing yet
      """
    And the page "src/shop/index" shows the text "A cart holds what a customer picked."
    And the decision list shows:
      """
      0001 Carts start empty · Accepted · 2026-12-01
      Chosen option: "Nothing", because a customer adds what they want.
      """
    And the page "docs/decisions/0001-carts-start-empty" lists the scenario "A new cart is empty" from "shop"

  @adr-0012
  Scenario: The documentation site shows the pages
    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        Scenario: A new cart is empty
          Given a new cart
          Then the cart holds 0 items
      """
    When the tests run and pages are written
    And the documentation site is built
    Then the site has a page for "src/shop/index" that reads "A new cart is empty"
    And the site has a page for "docs/decisions/0001-carts-start-empty" that reads "Chosen option"

  Scenario: Pages from several runs
    A project whose scenarios run in more than one runner joins their reports.

    Given the file "src/shop/__tests__/unit/cart.feature":
      """
      @adr-0001
      Feature: Cart
        Scenario: A new cart is empty
          Given a new cart
          Then the cart holds 0 items
      """
    And the file "src/shop/__tests__/unit/order.feature":
      """
      Feature: Order
        Scenario: A new order is empty
          Given a new cart
          Then the cart holds 0 items
      """
    When the tests of "src/shop/__tests__/unit/cart.feature" run and save their report as "cart.json"
    And the tests of "src/shop/__tests__/unit/order.feature" run and save their report as "order.json"
    And I run "kanon pages cart.json order.json"
    Then the output is:
      """
      Wrote .kanon/pages.json.
      """
    And the page "src/shop/index" shows the scenario "A new cart is empty":
      """
      Given a new cart
      Then the cart holds [0] items
      """
    And the page "src/shop/index" shows the scenario "A new order is empty":
      """
      Given a new cart
      Then the cart holds [0] items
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
