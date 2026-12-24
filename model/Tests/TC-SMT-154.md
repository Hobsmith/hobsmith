---
type: TestCase
id: TC-SMT-154
name: "Verify REQ-SMT-054 (in src/drive.rs)"
status: active
testLevel: L1
verifies:
  - REQ-SMT-054
sourceFile: repo:src/drive.rs
testFunctions:
  - function: "what_a_kind_may_never_write_is_known_before"
    scenario: "What a kind may never write is known before"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: A person shall be told what is missing before the first run, in words that say what to do

  Scenario: What a kind may never write is known before
    Given a product with a scripted agent in the place of a model
    When the steps of `what_a_kind_may_never_write_is_known_before` are carried out
    Then every assertion of that test holds
```
