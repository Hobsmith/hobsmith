---
type: TestCase
id: TC-SMT-016
name: "Verify that a failure that was there before is not blamed on a result, and is told"
status: active
testLevel: L4
verifies:
  - REQ-SMT-016
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_owner_hears_once_of_a_check_that_was_broken_before"
    scenario: "The owner hears once of a check that was broken before"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent. When a check counts as mended is
shown by `a_broken_check_is_told_once_until_it_passes_again` in `src/broken.rs`.

```gherkin
Feature: A failure that was there before

  Scenario: The owner hears once of a check that was broken before
    Given a check that fails on the product's branch
    When two items are worked on
    Then both results are merged, and neither is blamed for it
    And the owner is told of the broken check once
    And the status names it
```
