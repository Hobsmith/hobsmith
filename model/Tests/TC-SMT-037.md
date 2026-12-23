---
type: TestCase
id: TC-SMT-037
name: "Verify that a goal's usage is tracked and shown against its results"
status: review
testLevel: L4
verifies:
  - REQ-SMT-037
---

## Test Procedure

Uses the fixture product with one goal, a scripted fake planning agent and fake agents that report set usage per attempt.

```gherkin
Feature: Usage against results

  Scenario: Usage is shown against results for a goal
    Given a completed goal in which one step needed a retry
    When I ask Hobsmith for the goal's usage report
    Then it shows usage per accepted step, usage on the failed attempt and usage on planning

  Scenario: Usage never stops the work
    Given a goal whose steps report very high usage
    When I run hobsmith run on the goal
    Then every step runs and the goal is reported complete

  Scenario: A change in efficiency is visible
    Given the same goal run under two brief templates, one of which uses fewer tokens
    When I ask Hobsmith to compare the two runs
    Then the difference in tokens per accepted step is shown
```
