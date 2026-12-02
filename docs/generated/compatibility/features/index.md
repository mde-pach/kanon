# Shared features

`compatibility/features/`
{: .kanon-meta }

Kanon's behaviour, as scenarios that every package must pass.

## Baseline {: #baseline }

`baseline.feature`
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [an empty file **"src/shop/\_\_tests\_\_/cart.feature"**](#step-an-empty-file-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/order.feature"**](#step-an-empty-file-string)

<h3 id="recorded-violations-no-longer-fail">Recorded violations no longer fail</h3>

- **When** [I run **"kanon baseline"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)
- **And** [the file **".kanon-baseline.json"** is:](#step-the-file-string-is)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)
- **And** [it exits with code **0**](#step-it-exits-with-code-int)

<h3 id="a-new-violation-fails">A new violation fails</h3>

- **Given** [I ran **"kanon baseline"**](#step-i-ran-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/invoice.feature"**](#step-an-empty-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

<h3 id="a-fixed-violation-leaves-the-baseline">A fixed violation leaves the baseline</h3>

- **Given** [I ran **"kanon baseline"**](#step-i-ran-string)
- **And** [the file **"src/shop/\_\_tests\_\_/order.feature"** is removed](#step-the-file-string-is-removed)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)
- **And** [the file **".kanon-baseline.json"** is:](#step-the-file-string-is)

<h3 id="running-baseline-again-never-adds-a-violation">Running baseline again never adds a violation</h3>

- **Given** [I ran **"kanon baseline"**](#step-i-ran-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/invoice.feature"**](#step-an-empty-file-string)
- **When** [I run **"kanon baseline"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Block network {: #block-network }

`block-network.feature` · [ADR-0004](../../docs/decisions/0004-outgoing-connections-are-blocked.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)

<h3 id="an-outgoing-connection-fails-the-scenario">An outgoing connection fails the scenario</h3>

- **Given** [a step definition **"the payment is sent"** in **"src/shop/\_\_tests\_\_/integration"** that connects to **"203.0.113.7"**](#step-a-step-definition-string-in-string-that-connects-to-string)
- **And** [the file **"src/shop/\_\_tests\_\_/integration/payment.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario fails because an outgoing connection was blocked](#step-int-scenario-s-fail-s-because-an-outgoing-connection-was-blocked)

<h3 id="an-integration-scenario-may-connect-to-a-local-host">An integration scenario may connect to a local host</h3>

- **Given** [a step definition **"the stock is read"** in **"src/shop/\_\_tests\_\_/integration"** that connects to a local server](#step-a-step-definition-string-in-string-that-connects-to-a-local-server)
- **And** [the file **"src/shop/\_\_tests\_\_/integration/stock.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)

## Decision records {: #decision-records }

`decision-records.feature` · [ADR-0002](../../docs/decisions/0002-a-recorded-decision-is-accepted.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)

<h3 id="an-accepted-record-with-a-scenario-passes">An accepted record with a scenario passes</h3>

- **Given** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)
- **And** [it exits with code **0**](#step-it-exits-with-code-int)

<h3 id="only-accepted-and-superseded-are-allowed">Only accepted and superseded are allowed</h3>

- **Given** [the file "docs/decisions/0001-carts-start-empty.md":](#step-the-file-string)
- **When** [I run "kanon check"](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

??? example "Examples: Statuses MADR offers that Kanon refuses"

    - **Given** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

    <!-- -->

    - **Given** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

<h3 id="a-superseded-record-names-the-record-that-replaces-it">A superseded record names the record that replaces it</h3>

- **Given** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)
- **And** [it exits with code **1**](#step-it-exits-with-code-int)

<h3 id="a-record-needs-a-date">A record needs a date</h3>

- **Given** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Decisions are linked from scenarios only {: #decision-tags }

`decision-tags.feature` · [ADR-0007](../../docs/decisions/0007-code-never-names-a-decision.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **And** [the file **"docs/decisions/0002-carts-start-with-a-welcome-gift.md"**:](#step-the-file-string)

<h3 id="an-accepted-decision-that-no-scenario-shows-fails">An accepted decision that no scenario shows fails</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)
- **And** [it exits with code **1**](#step-it-exits-with-code-int)

### Rule: a tag must name a decision in force {: #rule-a-tag-must-name-a-decision-in-force }

<h4 id="tags-are-checked-against-the-decisions-they-name">Tags are checked against the decisions they name</h4>

- **Given** [the file "src/shop/\_\_tests\_\_/unit/cart.feature":](#step-the-file-string)
- **When** [I run "kanon check"](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

??? example "Examples: In force"

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

??? example "Examples: Not in force"

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

    <!-- -->

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

### Rule: code never names a decision {: #rule-code-never-names-a-decision }

<h4 id="a-decision-named-in-code-fails">A decision named in code fails</h4>

- **Given** [the file "src/shop/\_\_tests\_\_/unit/cart.feature":](#step-the-file-string)
- **And** [the file "<span class="kanon-placeholder">file</span>":](#step-the-file-string)
- **When** [I run "kanon check"](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

??? example "Examples"

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **And** [the file **"src/shop/cart.py"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

    <!-- -->

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **And** [the file **"src/shop/cart.ts"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

    <!-- -->

    - **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
    - **And** [the file **"src/shop/\_\_tests\_\_/unit/cart\_steps.py"**:](#step-the-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)

## Python doc comments are optional, checked when present {: #doc-comments-python }

`doc-comments-python.feature` · [ADR-0006](../../docs/decisions/0006-doc-comments-are-optional-checked-when-present.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)

<h3 id="a-python-docstring-that-names-a-missing-argument-fails">A Python docstring that names a missing argument fails</h3>

- **Given** [the file **"pyproject.toml"**:](#step-the-file-string)
- **And** [the file **"src/shop/cart.py"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Gherkin is parsed by Cucumber's official parsers {: #gherkin-parsing }

`gherkin-parsing.feature` · [ADR-0010](../../docs/decisions/0010-gherkin-is-parsed-only-by-cucumbers-official-parsers.md)
{: .kanon-meta }

<h3 id="a-syntax-error-is-reported-as-the-official-parser-words-it">A syntax error is reported as the official parser words it</h3>

- **Given** [a project](#step-a-project)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

<h3 id="keywords-in-another-language">Keywords in another language</h3>

- **Given** [a project](#step-a-project)
- **And** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/panier.feature"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)

## Links in hand-written documents {: #links }

`links.feature`
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [the file **"kanon.toml"**:](#step-the-file-string)
- **And** [the file **"docs/guides/start.md"**:](#step-the-file-string)
- **And** [the file **"README.md"**:](#step-the-file-string)

<h3 id="links-that-resolve">Links that resolve</h3>

- **Given** [the file **"README.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)

<h3 id="a-link-to-a-missing-file-fails">A link to a missing file fails</h3>

- **Given** [the file **"README.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

<h3 id="a-reference-to-a-missing-decision-fails">A reference to a missing decision fails</h3>

- **Given** [the file **"src/shop/README.md"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Packages {: #packages }

`packages.feature`
{: .kanon-meta }

<h3 id="one-core-checks-python-and-typescript-alike">One core checks Python and TypeScript alike</h3>

- **Given** [a project](#step-a-project)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart\_steps.py"**:](#step-the-file-string)
- **And** [the file **"src/web/\_\_tests\_\_/unit/cart.steps.ts"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

<h3 id="the-kanon-command-comes-with-the-package">The kanon command comes with the package</h3>

- **When** [I run **"kanon --version"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Pages come only from a passing run {: #pages }

`pages.feature` · [ADR-0005](../../docs/decisions/0005-pages-come-only-from-a-passing-run.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [the file **"docs/decisions/0001-carts-start-empty.md"**:](#step-the-file-string)
- **And** [step definitions in **"src/shop/\_\_tests\_\_/unit"**:](#step-step-definitions-in-string)

<h3 id="a-passing-run-writes-the-pages">A passing run writes the pages</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run and pages are written](#step-the-tests-run-and-pages-are-written)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)
- **And** [the page **"src/shop/index.md"** holds:](#step-the-page-string-holds)
- **And** [the page **"docs/decisions/index.md"** is:](#step-the-page-string-is)
- **And** [the page **"docs/decisions/0001-carts-start-empty.md"** holds:](#step-the-page-string-holds)

<h3 id="a-failing-run-writes-no-pages">A failing run writes no pages</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run and pages are written](#step-the-tests-run-and-pages-are-written)
- **Then** [**1** scenario fails](#step-int-scenario-s-fail-s)
- **And** [no pages are written](#step-no-pages-are-written)

## Every test is a Gherkin scenario {: #scenarios }

`scenarios.feature` · [ADR-0001](../../docs/decisions/0001-every-test-is-a-gherkin-scenario.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [step definitions in **"src/shop/\_\_tests\_\_/unit"**:](#step-step-definitions-in-string)

<h3 id="a-feature-file-runs-without-being-registered">A feature file runs without being registered</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)
- **And** [the steps ran:](#step-the-steps-ran)

<h3 id="a-step-with-no-definition-fails">A step with no definition fails</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario fails](#step-int-scenario-s-fail-s)

<h3 id="given-and-then-with-the-same-text-are-different-steps">Given and Then with the same text are different steps</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)
- **And** [the steps ran:](#step-the-steps-ran)

<h3 id="background-rule-and-scenario-outline">Background, Rule and Scenario Outline</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**2** scenarios pass](#step-int-scenario-s-pass-es)
- **And** [the steps ran:](#step-the-steps-ran)

<h3 id="data-tables-and-doc-strings">Data tables and doc strings</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)
- **And** [the steps ran:](#step-the-steps-ran)

<h3 id="keywords-in-another-language-2">Keywords in another language</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/panier.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)

<h3 id="two-definitions-for-the-same-step-fail">Two definitions for the same step fail</h3>

- **Given** [step definitions in **"src/shop/\_\_tests\_\_/unit/more"**:](#step-step-definitions-in-string)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario fails](#step-int-scenario-s-fail-s)

## Steps call only code from their own folder {: #step-imports }

`step-imports.feature` · [ADR-0003](../../docs/decisions/0003-unit-scenarios-replace-other-folders.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [an empty file **"src/shop/\_\_init\_\_.py"**](#step-an-empty-file-string)
- **And** [an empty file **"src/shop/pricing/\_\_init\_\_.py"**](#step-an-empty-file-string)
- **And** [the file **"src/shop/pricing/rates.py"**:](#step-the-file-string)
- **And** [the file **"src/shop/cart.py"**:](#step-the-file-string)

<h3 id="python-steps-import-their-own-folder-types-and-libraries">Python steps import their own folder, types and libraries</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart\_steps.py"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)

<h3 id="a-python-step-importing-another-folder-fails">A Python step importing another folder fails</h3>

- **Given** [the file **"src/shop/\_\_tests\_\_/unit/cart\_steps.py"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

<h3 id="typescript-steps-may-import-types-from-another-folder-not-values">TypeScript steps may import types from another folder, not values</h3>

- **Given** [the file **"src/web/pricing/rates.ts"**:](#step-the-file-string)
- **And** [the file **"src/web/\_\_tests\_\_/unit/cart.steps.ts"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Tests folders {: #tests-folders }

`tests-folders.feature` · [ADR-0001](../../docs/decisions/0001-every-test-is-a-gherkin-scenario.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)

<h3 id="scenarios-at-both-levels-with-shared-fixtures">Scenarios at both levels, with shared fixtures</h3>

- **Given** [an empty file **"src/shop/\_\_tests\_\_/conftest.py"**](#step-an-empty-file-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/unit/cart.feature"**](#step-an-empty-file-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/unit/cart\_steps.py"**](#step-an-empty-file-string)
- **And** [an empty file **"src/shop/\_\_tests\_\_/integration/checkout.feature"**](#step-an-empty-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is empty](#step-the-output-is-empty)

<h3 id="files-a-tests-folder-cannot-hold">Files a tests folder cannot hold</h3>

- **Given** [an empty file "<span class="kanon-placeholder">file</span>"](#step-an-empty-file-string)
- **When** [I run "kanon check"](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)
- **And** [it exits with code 1](#step-it-exits-with-code-int)

??? example "Examples"

    - **Given** [an empty file **"src/shop/\_\_tests\_\_/cart.feature"**](#step-an-empty-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)
    - **And** [it exits with code **1**](#step-it-exits-with-code-int)

    <!-- -->

    - **Given** [an empty file **"src/shop/\_\_tests\_\_/e2e/cart.feature"**](#step-an-empty-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)
    - **And** [it exits with code **1**](#step-it-exits-with-code-int)

    <!-- -->

    - **Given** [an empty file **"src/shop/\_\_tests\_\_/unit/notes.txt"**](#step-an-empty-file-string)
    - **When** [I run **"kanon check"**](#step-i-run-string)
    - **Then** [the output is:](#step-the-output-is)
    - **And** [it exits with code **1**](#step-it-exits-with-code-int)

<h3 id="a-declared-entry-point-must-exist">A declared entry point must exist</h3>

- **Given** [the file **"kanon.toml"**:](#step-the-file-string)
- **When** [I run **"kanon check"**](#step-i-run-string)
- **Then** [the output is:](#step-the-output-is)

## Unit scenarios replace other folders {: #unit-isolation }

`unit-isolation.feature` · [ADR-0003](../../docs/decisions/0003-unit-scenarios-replace-other-folders.md)
{: .kanon-meta }

Background
{: .kanon-label }

- **Given** [a project](#step-a-project)
- **And** [code in **"src/shop"** that calls code in **"src/shop/pricing"**](#step-code-in-string-that-calls-code-in-string)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"**:](#step-the-file-string)

<h3 id="a-unit-scenario-that-runs-another-folder-s-code-fails">A unit scenario that runs another folder's code fails</h3>

- **Given** [a step definition **"the cart is priced"** in **"src/shop/\_\_tests\_\_/unit"** that calls the code in **"src/shop"**](#step-a-step-definition-string-in-string-that-calls-the-code-in-string)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario fails because it ran code from **"src/shop/pricing"**](#step-int-scenario-s-fail-s-because-it-ran-code-from-string)

<h3 id="a-unit-scenario-that-replaces-the-other-folder-passes">A unit scenario that replaces the other folder passes</h3>

- **Given** [a step definition **"the cart is priced"** in **"src/shop/\_\_tests\_\_/unit"** that calls the code in **"src/shop"** with **"src/shop/pricing"** replaced](#step-a-step-definition-string-in-string-that-calls-the-code-in-string-with-string-replaced)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)

<h3 id="an-integration-scenario-runs-other-folders-for-real">An integration scenario runs other folders for real</h3>

- **Given** [a step definition **"the cart is priced"** in **"src/shop/\_\_tests\_\_/integration"** that calls the code in **"src/shop"**](#step-a-step-definition-string-in-string-that-calls-the-code-in-string)
- **And** [the file **"src/shop/\_\_tests\_\_/integration/cart.feature"**:](#step-the-file-string)
- **And** [the file **"src/shop/\_\_tests\_\_/unit/cart.feature"** is removed](#step-the-file-string-is-removed)
- **When** [the tests run](#step-the-tests-run)
- **Then** [**1** scenario passes](#step-int-scenario-s-pass-es)

## Steps {: #steps }

<h3 id="step-a-project"><span class="kanon-keyword">Given</span> <code>a project</code></h3>

`bindings/python/compatibility/conftest.py:76` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-an-empty-file-string"><span class="kanon-keyword">Given</span> <code>an empty file {string}</code></h3>

`bindings/python/compatibility/conftest.py:86` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-i-run-string"><span class="kanon-keyword">When</span> <code>I run {string}</code></h3>

`bindings/python/compatibility/conftest.py:115` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-output-is"><span class="kanon-keyword">Then</span> <code>the output is:</code></h3>

`bindings/python/compatibility/conftest.py:120` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-file-string-is"><span class="kanon-keyword">Then</span> <code>the file {string} is:</code></h3>

`bindings/python/compatibility/conftest.py:135` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-output-is-empty"><span class="kanon-keyword">Then</span> <code>the output is empty</code></h3>

`bindings/python/compatibility/conftest.py:125` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-it-exits-with-code-int"><span class="kanon-keyword">Then</span> <code>it exits with code {int}</code></h3>

`bindings/python/compatibility/conftest.py:130` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-i-ran-string"><span class="kanon-keyword">Given</span> <code>I ran {string}</code></h3>

`bindings/python/compatibility/conftest.py:110` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-file-string-is-removed"><span class="kanon-keyword">Given</span> <code>the file {string} is removed</code></h3>

`bindings/python/compatibility/conftest.py:91` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-a-step-definition-string-in-string-that-connects-to-string"><span class="kanon-keyword">Given</span> <code>a step definition {string} in {string} that connects to {string}</code></h3>

`bindings/python/compatibility/conftest.py:177` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-file-string"><span class="kanon-keyword">Given</span> <code>the file {string}:</code></h3>

`bindings/python/compatibility/conftest.py:81` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-tests-run"><span class="kanon-keyword">When</span> <code>the tests run</code></h3>

`bindings/python/compatibility/conftest.py:257` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-int-scenario-s-fail-s-because-an-outgoing-connection-was-blocked"><span class="kanon-keyword">Then</span> <code>{int} scenario(s) fail(s) because an outgoing connection was blocked</code></h3>

`bindings/python/compatibility/conftest.py:282` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-a-step-definition-string-in-string-that-connects-to-a-local-server"><span class="kanon-keyword">Given</span> <code>a step definition {string} in {string} that connects to a local server</code></h3>

`bindings/python/compatibility/conftest.py:190` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-int-scenario-s-pass-es"><span class="kanon-keyword">Then</span> <code>{int} scenario(s) pass(es)</code></h3>

`bindings/python/compatibility/conftest.py:272` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-step-definitions-in-string"><span class="kanon-keyword">Given</span> <code>step definitions in {string}:</code></h3>

`bindings/python/compatibility/conftest.py:159` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-tests-run-and-pages-are-written"><span class="kanon-keyword">When</span> <code>the tests run and pages are written</code></h3>

`bindings/python/compatibility/conftest.py:262` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-page-string-holds"><span class="kanon-keyword">Then</span> <code>the page {string} holds:</code></h3>

`bindings/python/compatibility/conftest.py:303` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-page-string-is"><span class="kanon-keyword">Then</span> <code>the page {string} is:</code></h3>

`bindings/python/compatibility/conftest.py:309` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-int-scenario-s-fail-s"><span class="kanon-keyword">Then</span> <code>{int} scenario(s) fail(s)</code></h3>

`bindings/python/compatibility/conftest.py:277` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-no-pages-are-written"><span class="kanon-keyword">Then</span> <code>no pages are written</code></h3>

`bindings/python/compatibility/conftest.py:314` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-the-steps-ran"><span class="kanon-keyword">Then</span> <code>the steps ran:</code></h3>

`bindings/python/compatibility/conftest.py:294` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-code-in-string-that-calls-code-in-string"><span class="kanon-keyword">Given</span> <code>code in {string} that calls code in {string}</code></h3>

`bindings/python/compatibility/conftest.py:206` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-a-step-definition-string-in-string-that-calls-the-code-in-string"><span class="kanon-keyword">Given</span> <code>a step definition {string} in {string} that calls the code in {string}</code></h3>

`bindings/python/compatibility/conftest.py:216` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-int-scenario-s-fail-s-because-it-ran-code-from-string"><span class="kanon-keyword">Then</span> <code>{int} scenario(s) fail(s) because it ran code from {string}</code></h3>

`bindings/python/compatibility/conftest.py:288` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

<h3 id="step-a-step-definition-string-in-string-that-calls-the-code-in-string-with-string-replaced"><span class="kanon-keyword">Given</span> <code>a step definition {string} in {string} that calls the code in {string} with {string} replaced</code></h3>

`bindings/python/compatibility/conftest.py:228` · fixtures: [sample](#fixture-sample)
{: .kanon-meta }

## Fixtures {: #fixtures }

<h3 id="fixture-sample"><span class="kanon-keyword">fixture</span> sample</h3>

`bindings/python/compatibility/conftest.py` · scope function · uses `tmp_path`
{: .kanon-meta }

An empty sample project folder.

Used by [`a project`](#step-a-project), [`an empty file {string}`](#step-an-empty-file-string), [`I run {string}`](#step-i-run-string), [`the output is:`](#step-the-output-is), [`the file {string} is:`](#step-the-file-string-is), [`the output is empty`](#step-the-output-is-empty), [`it exits with code {int}`](#step-it-exits-with-code-int), [`I ran {string}`](#step-i-ran-string), [`the file {string} is removed`](#step-the-file-string-is-removed), [`a step definition {string} in {string} that connects to {string}`](#step-a-step-definition-string-in-string-that-connects-to-string), [`the file {string}:`](#step-the-file-string), [`the tests run`](#step-the-tests-run), [`{int} scenario(s) fail(s) because an outgoing connection was blocked`](#step-int-scenario-s-fail-s-because-an-outgoing-connection-was-blocked), [`a step definition {string} in {string} that connects to a local server`](#step-a-step-definition-string-in-string-that-connects-to-a-local-server), [`{int} scenario(s) pass(es)`](#step-int-scenario-s-pass-es), [`step definitions in {string}:`](#step-step-definitions-in-string), [`the tests run and pages are written`](#step-the-tests-run-and-pages-are-written), [`the page {string} holds:`](#step-the-page-string-holds), [`the page {string} is:`](#step-the-page-string-is), [`{int} scenario(s) fail(s)`](#step-int-scenario-s-fail-s), [`no pages are written`](#step-no-pages-are-written), [`the steps ran:`](#step-the-steps-ran), [`code in {string} that calls code in {string}`](#step-code-in-string-that-calls-code-in-string), [`a step definition {string} in {string} that calls the code in {string}`](#step-a-step-definition-string-in-string-that-calls-the-code-in-string), [`{int} scenario(s) fail(s) because it ran code from {string}`](#step-int-scenario-s-fail-s-because-it-ran-code-from-string), [`a step definition {string} in {string} that calls the code in {string} with {string} replaced`](#step-a-step-definition-string-in-string-that-calls-the-code-in-string-with-string-replaced)
{: .kanon-meta }

<h3 id="fixture-tmp-path"><span class="kanon-keyword">fixture</span> tmp_path</h3>

from pytest · [pytest documentation](https://docs.pytest.org/en/latest/)
{: .kanon-meta }

