---
type: TestCase
id: TC-SMT-007
name: "Verify that Hobsmith reads the briefing, claims the item and refuses items it must not start"
status: review
testLevel: L1
verifies:
  - REQ-SMT-007
---

## Test Procedure

Uses a fake `syscribe` that records the commands it is given.

```gherkin
Feature: Read and claim

  Scenario: The item is read and claimed before the agent starts
    Given a ready work item
    When Hobsmith runs the work item
    Then the briefing was requested from the model
    And the item was claimed before the agent adapter was started

  Scenario: An item claimed by another actor is refused
    Given a work item claimed by another actor
    When Hobsmith runs the work item
    Then no agent is started
    And the error names the other actor

  Scenario: A blocked or done item is refused
    Given a work item blocked by an unfinished item
    When Hobsmith runs the work item
    Then no agent is started
    And the error names the blocking item
```
