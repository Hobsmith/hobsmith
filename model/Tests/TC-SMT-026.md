---
type: TestCase
id: TC-SMT-026
name: "Verify the decision of what can start, and the reasons for the rest"
status: review
testLevel: L1
verifies:
  - REQ-SMT-026
---

## Test Procedure

A table-driven test of the decision function: each row gives a model snapshot, a configuration and recorded verdicts, and the expected actions. Uses a fake `syscribe`.

```gherkin
Feature: What to do next

  Scenario: A ready item is offered
    Given a model-ready work item whose kind is defined and whose entry conditions hold
    When the decision is computed
    Then the item is offered with its first step and agent profile

  Scenario: Each obstacle is reported with whose turn it is
    Given work items that are respectively claimed by another actor, blocked by an item, waiting on an open question, of an undefined kind, and failing an entry condition
    When the decision is computed
    Then none is offered
    And each is listed with its reason and with a person, an agent or a work item as the one to act

  Scenario: Capacity limits what is offered
    Given two ready items whose first steps use the same model endpoint with a capacity of one
    When the decision is computed
    Then one is offered and the other is listed as waiting for capacity

  Scenario: The decision is repeatable and reads only
    Given any snapshot of model, configuration and verdicts
    When the decision is computed twice
    Then both results are equal
    And the model and the journal are unchanged
```
