---
type: TestCase
id: TC-SMT-044
name: "Verify REQ-SMT-044"
status: review
testLevel: L4
verifies:
  - REQ-SMT-044
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_drive_that_is_killed_goes_on_where_it_was"
    scenario: "A drive that is killed goes on where it was"
  - function: "an_item_that_is_rewritten_or_out_of_time_loses_neither_work_nor_tries"
    scenario: "An item that ran out of time keeps its work"
  - function: "a_blocked_author_keeps_what_it_did"
    scenario: "A blocked author keeps what it did"
  - function: "an_action_that_was_cut_short_is_not_simply_done_again"
    scenario: "An action that was cut short is not simply done again"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall lose no work when it is stopped, and shall go on where it was

  Scenario: A drive that is killed goes on where it was
    Given a product with a scripted agent in the place of a model
    When the steps of `a_drive_that_is_killed_goes_on_where_it_was` are carried out
    Then every assertion of that test holds

  Scenario: An item that ran out of time keeps its work
    Given a product with a scripted agent in the place of a model
    When the steps of `an_item_that_is_rewritten_or_out_of_time_loses_neither_work_nor_tries` are carried out
    Then every assertion of that test holds

  Scenario: A blocked author keeps what it did
    Given a product with a scripted agent in the place of a model
    When the steps of `a_blocked_author_keeps_what_it_did` are carried out
    Then every assertion of that test holds

  Scenario: An action that was cut short is not simply done again
    Given a product with a scripted agent in the place of a model
    When the steps of `an_action_that_was_cut_short_is_not_simply_done_again` are carried out
    Then every assertion of that test holds
```
