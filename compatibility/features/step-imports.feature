@adr-0003
Feature: Steps call only code from their own folder

  Step definitions and fixtures import code from their own folder. Types,
  interfaces and fixtures from elsewhere are allowed, and so are libraries.

  Background:
    Given a project
    And an empty file "src/shop/__init__.py"
    And an empty file "src/shop/pricing/__init__.py"
    And the file "src/shop/pricing/rates.py":
      """
      RATE = 2
      """
    And the file "src/shop/cart.py":
      """
      from shop.pricing.rates import RATE
      """

  Scenario: Python steps import their own folder, types and libraries
    Given the file "src/shop/__tests__/unit/cart_steps.py":
      """
      from typing import TYPE_CHECKING

      import pytest

      from shop import cart

      if TYPE_CHECKING:
          from shop.pricing.rates import RATE
      """
    When I run "kanon check"
    Then the output is empty

  Scenario: A Python step importing another folder fails
    Given the file "src/shop/__tests__/unit/cart_steps.py":
      """
      from shop.pricing import rates
      """
    When I run "kanon check"
    Then the output is:
      """
      src/shop/__tests__/unit/cart_steps.py:1: step-imports: Steps call only code from their own folder (src/shop): shop.pricing is in src/shop/pricing.
      Found 1 violation.
      """

  Scenario: TypeScript steps may import types from another folder, not values
    Given the file "src/web/pricing/rates.ts":
      """
      export const rate = 2;
      export type Rate = number;
      """
    And the file "src/web/__tests__/unit/cart.steps.ts":
      """
      import type { Rate } from '../../pricing/rates';
      import { rate } from '../../pricing/rates';
      """
    When I run "kanon check"
    Then the output is:
      """
      src/web/__tests__/unit/cart.steps.ts:2: step-imports: Steps call only code from their own folder (src/web): ../../pricing/rates is in src/web/pricing.
      Found 1 violation.
      """
