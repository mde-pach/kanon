@typescript
@adr-0006
Feature: TypeScript doc comments are optional, checked when present

  Background:
    Given a project

  Scenario: A TSDoc comment that names a missing parameter fails
    Given the file "src/web/cart.ts":
      """
      /**
       * Adds up the prices.
       * @param amounts - The prices to add.
       */
      export function total(prices: number[]): number {
        return prices.reduce((sum, price) => sum + price, 0);
      }

      export function count(items: string[]): number {
        return items.length;
      }
      """
    When I run "kanon check"
    Then the output is:
      """
      src/web/cart.ts:3: doc-comment: Expected @param names to be "prices". Got "amounts".
      Found 1 violation.
      """
