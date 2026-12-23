---
type: TestCase
id: TC-SMT-020
name: "Verify that time and cost limits stop an agent"
status: review
testLevel: L1
verifies:
  - REQ-SMT-020
---

## Test Procedure

Uses a stub agent process that spawns a child and never exits.

```gherkin
Feature: Limits

  Scenario: The wall-clock limit stops the agent and its children
    Given a stub agent that starts a child process and sleeps
    When the wall-clock limit passes
    Then the agent and its child are no longer running
    And the attempt is classified as limit reached

  Scenario: The token limit stops the agent
    Given a stub agent whose reported usage exceeds the token limit
    When the usage is received
    Then the agent is stopped
    And the attempt is classified as limit reached
```
