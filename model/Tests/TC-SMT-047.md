---
type: TestCase
id: TC-SMT-047
name: "Verify REQ-SMT-047"
status: review
testLevel: L4
verifies:
  - REQ-SMT-047
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "an_item_that_recurs_is_done_for_this_time_and_comes_back"
    scenario: "An item that recurs is done for this time and comes back"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Work that comes back shall be done again when it is due, for as long as its owner wants it

  Scenario: An item that recurs is done for this time and comes back
    Given a product with a scripted agent in the place of a model
    When the steps of `an_item_that_recurs_is_done_for_this_time_and_comes_back` are carried out
    Then every assertion of that test holds
```
