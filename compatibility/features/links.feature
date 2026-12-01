Feature: Links in hand-written documents

  Links and @adr- references in READMEs and custom documents must resolve.

  Background:
    Given the file "kanon.toml":
      """
      [docs]
      include = ["docs/guides"]
      """
    And the file "docs/guides/start.md":
      """
      # Getting started

      Back to the [home page](../../README.md).
      """
    And the file "README.md":
      """
      # Shop
      """

  Scenario: Links that resolve
    Given the file "README.md":
      """
      # Shop

      Read the [guide](docs/guides/start.md) or [the site](https://example.com).
      """
    When I run "kanon check"
    Then the output is empty

  Scenario: A link to a missing file fails
    Given the file "README.md":
      """
      # Shop

      Read the [guide](docs/guides/missing.md).
      """
    When I run "kanon check"
    Then the output is:
      """
      README.md:3: broken-link: The link docs/guides/missing.md points at no file.
      Found 1 violation.
      """

  Scenario: A reference to a missing decision fails
    Given the file "src/shop/README.md":
      """
      # Shop

      Prices follow @adr-0004.
      """
    When I run "kanon check"
    Then the output is:
      """
      src/shop/README.md:3: broken-link: @adr-0004 names no recorded decision.
      Found 1 violation.
      """
