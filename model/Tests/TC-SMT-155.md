---
type: TestCase
id: TC-SMT-155
name: "Verify REQ-SMT-056"
status: active
testLevel: L4
verifies:
  - REQ-SMT-056
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_brief_can_be_seen_before_it_runs_and_is_the_one_the_agent_gets"
    scenario: "The brief is seen before it runs, with its reasons"
---

The tests are written in Rust and use no model and no network.

```gherkin
Feature: REQ-SMT-056

  Scenario: The brief is seen before it runs, with its reasons
    Given a product with templates and skills
    When the steps of `the_brief_can_be_seen_before_it_runs_and_is_the_one_the_agent_gets` are carried out
    Then every assertion of that test holds
```
