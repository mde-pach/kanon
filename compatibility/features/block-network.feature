@adr-0004
Feature: Block network

  Every connection is blocked except to local hosts. Integration scenarios may
  use the local network.

  Background:
    Given a project

  Scenario: An outgoing connection fails the scenario
    Given a step definition "the payment is sent" in "src/shop/__tests__/integration" that connects to "203.0.113.7"
    And the file "src/shop/__tests__/integration/payment.feature":
      """
      Feature: Payment
        Scenario: Paying
          When the payment is sent
      """
    When the tests run
    Then 1 scenario fails because an outgoing connection was blocked

  Scenario: An integration scenario may connect to a local host
    Given a step definition "the stock is read" in "src/shop/__tests__/integration" that connects to a local server
    And the file "src/shop/__tests__/integration/stock.feature":
      """
      Feature: Stock
        Scenario: Reading the stock
          When the stock is read
      """
    When the tests run
    Then 1 scenario passes
