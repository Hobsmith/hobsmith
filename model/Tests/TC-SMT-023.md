---
type: TestCase
id: TC-SMT-023
name: "Verify evidence in the model and operation without the journal"
status: review
testLevel: L1
verifies:
  - REQ-SMT-023
---

## Test Procedure

Uses a temporary model and the real `syscribe`.

```gherkin
Feature: Evidence and recovery

  Scenario: A pass records evidence on the work item
    Given an attempt that passes every gate
    When the run completes
    Then the work item in the model lists the commit of record as evidence
    And the model validates

  Scenario: Hobsmith starts without a journal
    Given a model with one done and one ready work item, and no journal file
    When Hobsmith runs the ready work item
    Then a new journal is created and the run proceeds
```
