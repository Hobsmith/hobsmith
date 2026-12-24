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

  Scenario: Silence stops the agent
    Given a stub agent that prints nothing
    When the time of silence that its profile allows has passed
    Then the agent is stopped
    And the attempt is classified as limit reached

  Scenario: A session whose context is full hands over
    Given a profile that says at how many tokens a session hands over
    When the session has reached them
    Then it writes a note, and a fresh session goes on from it

  Scenario: The files are kept
    Given an attempt that is stopped at its limit with files written
    When the next attempt starts
    Then it goes on from these files
```
