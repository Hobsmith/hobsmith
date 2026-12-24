---
type: TestCase
id: TC-SMT-027
name: "Verify that an interrupted item goes on where it was"
status: active
testLevel: L4
verifies:
  - REQ-SMT-027
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_drive_that_is_killed_goes_on_where_it_was"
    scenario: "A drive that is killed goes on where it was"
  - function: "an_item_that_is_rewritten_or_out_of_time_loses_neither_work_nor_tries"
    scenario: "An item whose text is changed loses no work"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent.

```gherkin
Feature: Going on after an interruption

  Scenario: A drive that is killed goes on where it was
    Given an item in the middle of its workflow
    When the drive is killed and started again
    Then the item goes on at the step where it was, with what was written

  Scenario: An item whose text is changed loses no work
    Given an item with a result
    When its text is changed, or its time runs out
    Then its author goes on from the result
```
