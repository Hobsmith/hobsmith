---
type: TestCase
id: TC-SMT-039
name: "Verify the recording of usage and the usage report"
status: review
testLevel: L1
verifies:
  - REQ-SMT-039
---

## Test Procedure

Uses a temporary journal, a fake agent adapter with set usage per attempt, and a fake gateway that reports usage.

```gherkin
Feature: Usage

  Scenario: Usage is recorded in every unit reported
    Given an attempt under an ecosystem that reports tokens, cost and credits
    When the attempt is recorded
    Then all three and the elapsed time are recorded

  Scenario: A figure that is not reported is recorded as unknown
    Given an attempt under a profile that reports tokens but no cost
    When the attempt is recorded
    Then its tokens are recorded and its cost is recorded as unknown, not zero

  Scenario: The gateway's figure is preferred
    Given an attempt for which the agent and the gateway report different usage
    When the attempt is recorded
    Then the gateway's figure is the one reported

  Scenario: The report splits usage by result and by source
    Given attempts across two ecosystems and two task kinds, some passing and some not, and a planning round
    When the usage report for the period is produced
    Then it gives usage per accepted step, on failed attempts and on planning
    And each split by ecosystem, model and task kind

  Scenario: Checking agents' usage is shown separately
    Given a step judged by a checking agent that reported usage
    When the report is produced
    Then the checking agent's usage appears under checking and not under the accepted step

  Scenario: The report is available to a program
    When the report is produced as JSON
    Then it parses and carries the same figures as the report for a person

  Scenario: The report shows how often each profile declares a task blocked
    Given attempts under two profiles, one of which ended blocked twice
    When the report is produced
    Then it shows two blocked attempts for that profile and none for the other

  Scenario: Accumulated usage refuses nothing
    Given a period in which a very large amount has already been used
    When a ready step is evaluated
    Then the step is started
```
