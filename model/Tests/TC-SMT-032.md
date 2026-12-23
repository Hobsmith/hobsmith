---
type: TestCase
id: TC-SMT-032
name: "Verify that Hobsmith drives a goal to completion with rolling planning"
status: review
testLevel: L1
verifies:
  - REQ-SMT-032
---

## Test Procedure

Uses a temporary model with one goal, a fake planning agent that returns a scripted proposal per
round, and a fake agent adapter whose step outcomes are set by the test.

```gherkin
Feature: Driving a goal

  Scenario: Two planning rounds complete a goal
    Given a planning agent that proposes two steps, then one more step, then nothing
    And steps that all pass
    When I run hobsmith run on the goal
    Then the steps ran in dependency order
    And planning ran again after the first two steps and after the third
    And the goal is reported as awaiting a person's confirmation, not complete
    When a person confirms the goal
    Then the goal is reported complete

  Scenario: A project may do without confirmation
    Given a configuration that says top-level goals need no confirmation
    And a planning agent that proposes one step, then nothing
    When I run hobsmith run on the goal
    Then the goal is reported complete without a person acting

  Scenario: A goal with sub-goals is complete only when they are
    Given a planning agent that proposes two sub-goals for a product goal, and one step for each sub-goal
    And steps that all pass
    When I run hobsmith run on the product goal
    Then each sub-goal was planned and driven in turn
    And neither sub-goal waited for a person's confirmation
    And the product goal awaits confirmation only after both sub-goals are finished

  Scenario: An escalated step leads to planning again
    Given a planning agent that proposes a step, and after its escalation proposes a different step
    And a first step that is escalated and a second that passes
    When I run hobsmith run on the goal
    Then the second step ran
    And the escalation of the first is reported

  Scenario: A goal whose steps all wait on a person stops with the reason
    Given a planning agent that proposes one step needing the owner's approval
    When I run hobsmith run on the goal
    Then the run stops and reports that it waits on a person
    And nothing reserved for a person has been marked

  Scenario: Planning that makes no progress goes to a person
    Given a goal that is not complete and a planning agent that keeps proposing nothing new
    And a limit of two such rounds
    When I run hobsmith run on the goal
    Then planning ran twice
    And the goal is handed to a person
```
