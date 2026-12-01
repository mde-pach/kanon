@adr-0003
Feature: Unit scenarios replace other folders

  A unit scenario runs its own folder's code for real. Code from any other folder
  is replaced by a test double.

  Background:
    Given a project
    And code in "src/shop" that calls code in "src/shop/pricing"
    And the file "src/shop/__tests__/unit/cart.feature":
      """
      Feature: Cart
        Scenario: Pricing a cart
          When the cart is priced
      """

  Scenario: A unit scenario that runs another folder's code fails
    Given a step definition "the cart is priced" in "src/shop/__tests__/unit" that calls the code in "src/shop"
    When the tests run
    Then 1 scenario fails because it ran code from "src/shop/pricing"

  Scenario: A unit scenario that replaces the other folder passes
    Given a step definition "the cart is priced" in "src/shop/__tests__/unit" that calls the code in "src/shop" with "src/shop/pricing" replaced
    When the tests run
    Then 1 scenario passes

  Scenario: An integration scenario runs other folders for real
    Given a step definition "the cart is priced" in "src/shop/__tests__/integration" that calls the code in "src/shop"
    And the file "src/shop/__tests__/integration/cart.feature":
      """
      Feature: Cart
        Scenario: Pricing a cart
          When the cart is priced
      """
    And the file "src/shop/__tests__/unit/cart.feature" is removed
    When the tests run
    Then 1 scenario passes
