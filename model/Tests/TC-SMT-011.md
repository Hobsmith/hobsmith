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
Feature: Escalation

  Scenario: Exhausted attempts produce an escalation packet
    Given attempts that all fail
    When the run completes
    Then the exit status is failure
    And the packet lists each attempt's diff, failing checks and recorded usage
    And the model validates and the work item is not done

  Scenario: An agent that declares the task blocked ends the attempts
    Given an agent that reports the task as blocked with a reason
    When the attempt ends
    Then no further attempt is started
    And the packet contains the agent's reason
```
