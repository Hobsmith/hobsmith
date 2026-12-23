---
type: TestCase
id: TC-SMT-012
name: "Verify that Hobsmith takes no decision reserved for a person"
status: review
testLevel: L1
verifies:
  - REQ-SMT-012
---

## Test Procedure

Uses a fake `syscribe` that records the commands it is given.

```gherkin
Feature: Reserved decisions

  Scenario: Hobsmith issues no reserved command
    Given a complete run of a work item
    When the commands sent to the model are inspected
    Then none approves a requirement, accepts a decision or answers a question

  Scenario: A work item with an open question is not started
    Given a work item with an open question
    When Hobsmith runs the work item
    Then no agent is started
    And the error names the question

  Scenario: A needed decision is recorded as a question
    Given an agent that reports the task as blocked with a reason
    When the attempt ends
    Then a question with that reason is added to the work item
```
