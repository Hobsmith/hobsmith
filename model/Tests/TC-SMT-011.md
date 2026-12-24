---
type: TestCase
id: TC-SMT-011
name: "Verify escalation to a person and the escalation packet"
status: review
testLevel: L1
verifies:
  - REQ-SMT-011
---

## Test Procedure

Uses a fake agent adapter and a temporary model.

```gherkin
Feature: Handing over to a person

  Scenario: The attempts end without a pass
    Given a workflow that ends in `hobsmith:pause`, and attempts that all fail
    When the run completes
    Then the exit status is that of an item which waits for a person
    And the reason is given, and the alarm that is set up was sent
    And the model validates and the work item is not done
    And the history shows each attempt with its checks and its usage

  Scenario: An agent that declares the item blocked
    Given an agent that changes a file and reports the item as blocked with a reason
    When the attempt ends
    Then no further attempt is started
    And a question on the item gives the agent's reason
    And the next run goes on from the changed file
```
