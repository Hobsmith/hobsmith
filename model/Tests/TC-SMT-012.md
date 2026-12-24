---
type: TestCase
id: TC-SMT-012
name: "Verify that Hobsmith takes no decision reserved for a person"
status: active
testLevel: L4
verifies:
  - REQ-SMT-012
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_result_that_takes_a_persons_decision_is_refused"
    scenario: "A result that takes a person's decision is refused"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent.

```gherkin
Feature: Decisions kept for a person

  Scenario: A result that takes a person's decision is refused
    Given a project that keeps the acceptance of decisions for a person
    And an item with an open question
    When that item is run by hand
    Then no agent is started, and the question is named
    When the agent of another item approves a requirement, accepts a decision and answers a question in the files
    Then its result is refused, and it is told each of the three
    And after its next attempt all three are as they were
```
