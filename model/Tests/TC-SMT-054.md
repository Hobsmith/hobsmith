---
type: TestCase
id: TC-SMT-054
name: "Verify REQ-SMT-054"
status: review
testLevel: L4
verifies:
  - REQ-SMT-054
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_sandbox_that_does_not_work_here_is_said_before_the_first_run"
    scenario: "What does not work here is said before the first run"
  - function: "a_namesake_does_not_get_the_state_of_another"
    scenario: "A namesake does not get the state of another"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: A person shall be told what is missing before the first run, in words that say what to do

  Scenario: What does not work here is said before the first run
    Given a product with a scripted agent in the place of a model
    When the steps of `a_sandbox_that_does_not_work_here_is_said_before_the_first_run` are carried out
    Then every assertion of that test holds

  Scenario: A namesake does not get the state of another
    Given a product with a scripted agent in the place of a model
    When the steps of `a_namesake_does_not_get_the_state_of_another` are carried out
    Then every assertion of that test holds
```
