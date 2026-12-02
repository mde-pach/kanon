@adr-0005
Feature: Pages come only from a passing run

  After a run in which every scenario passed, Kanon writes the documentation model to
  .kanon/pages.json. Each package renders it with the documentation tool of its language.
  In this feature a step's matched values are written in brackets, and pages are named by
  their title.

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
    And the page "Cart" shows the scenario "A new cart is empty":
      """
      Given a new cart
      Then the cart holds [0] items
      And the receipt reads:
          Nothing yet
      """
    And the page "Cart" shows the text "A cart holds what a customer picked."
    And the decision list shows:
      """
      0001 Carts start empty · Accepted · 2026-12-01
      Chosen option: "Nothing", because a customer adds what they want.
      """
    And the page "0001 Carts start empty" lists the scenario "A new cart is empty" from "Cart"

  @adr-0014
  Scenario: Areas list their features, with the first sentence of each README
    Given the file "src/shop/README.md":
      """
      # Shop

      Sells what the customers picked. It keeps a cart per customer.
      """
    And the file "src/shop/__tests__/unit/cart.feature":
      """
      Feature: Cart
        A cart holds what a customer picked. It starts empty.

        Scenario: A new cart is empty
          Given a new cart
          Then the cart holds 0 items
      """
    When the tests run and pages are written
    Then the page "How it's built" lists "Shop": "Sells what the customers picked."
    And the page "Shop" lists "Cart": "A cart holds what a customer picked."
    And the page "Shop" shows the text "It keeps a cart per customer."

  @adr-0014
  Scenario: Entry points say what the system does
    Given the file "kanon.toml":
      """
      [[entrypoint]]
      name = "Shop front"
      path = "src/front"
      """
    And step definitions in "src/front/__tests__/integration":
      | keyword | expression          |
      | When    | a customer checks out |
      | Then    | the order is placed   |
    And the file "src/front/__tests__/integration/checkout.feature":
      """
      Feature: Checkout
        A customer pays for their cart.

        Scenario: Checking out places the order
          When a customer checks out
          Then the order is placed
      """
    When the tests run and pages are written
    Then the page "What it does" lists "Shop front"
    And the page "Shop front" lists "Checkout": "A customer pays for their cart."
    And the page "Checkout" says how it is tested:
      """
      These scenarios drive Shop front from outside, with the whole system behind it.
      """

  @adr-0014 @fixtures
  Scenario: A Feature says how it is tested, from its fixtures' doc comments and code
    Given a fixture "basket" in "src/shop/__tests__/unit" documented "A new, empty basket. It has no owner."
    And a step definition "an empty basket" in "src/shop/__tests__/unit" that uses the fixture "basket"
    And the file "src/shop/__tests__/unit/basket.feature":
      """
      Feature: Basket
        Scenario: A basket starts empty
          Given an empty basket
      """
    When the tests run and pages are written
    Then 1 scenario passes
    And the page "Basket" says how it is tested:
      """
      These scenarios run the shop code on its own; code from other folders is replaced. They start from:
      - basket: A new, empty basket.
      """
    And the page "basket" shows the text "A new, empty basket. It has no owner."
    And the step definition "an empty basket" shows its code, without its doc comment
    And the page "basket" shows its code, without its doc comment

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
    Then the site's page "Cart" reads "A new cart is empty"
    And the site's page "0001 Carts start empty" reads "Chosen option"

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
    And the page "Cart" shows the scenario "A new cart is empty":
      """
      Given a new cart
      Then the cart holds [0] items
      """
    And the page "Order" shows the scenario "A new order is empty":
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
