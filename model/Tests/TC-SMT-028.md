---
type: TestCase
id: TC-SMT-028
name: "Verify waiting on a person"
status: review
testLevel: L1
verifies:
  - REQ-SMT-028
---

## Test Procedure

Uses a pipeline with a step that needs a person's decision, and a temporary model.

```gherkin
Feature: Human gates

  Scenario: A human step records what is needed and frees the item
    Given a work item that reaches a step needing a person's decision
    When the step is evaluated
    Then what is needed is recorded on the work item in the model
    And Hobsmith's claim on the item is released
    And the item is listed as waiting on a person

  Scenario: Other work is not held up
    Given one item waiting on a person and another ready item
    When the decision is computed
    Then the ready item is offered

  Scenario: The item continues once the person has acted
    Given an item waiting on a person
    When the person records the decision in the model
    And the decision is computed again
    Then the item's next step is due
```
