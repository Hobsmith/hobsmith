---
type: TestCase
id: TC-SMT-149
name: "Verify REQ-SMT-049 (in src/journal.rs)"
status: active
testLevel: L1
verifies:
  - REQ-SMT-049
sourceFile: repo:src/journal.rs
testFunctions:
  - function: "many_at_once_wait_for_each_other"
    scenario: "Many that write at once wait for each other"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: A message of any channel shall be able to become work, and its sender shall hear of it

  Scenario: Many that write at once wait for each other
    Given a product with a scripted agent in the place of a model
    When the steps of `many_at_once_wait_for_each_other` are carried out
    Then every assertion of that test holds
```
