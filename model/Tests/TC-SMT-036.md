---
type: TestCase
id: TC-SMT-036
name: "Verify generation, supply, checking and pinning of agent assets"
status: review
testLevel: L1
verifies:
  - REQ-SMT-036
---

## Test Procedure

Uses a neutral asset source with one skill, one agent definition and one tool configuration, two fake ecosystems with different asset forms, and a fake evaluation check.

```gherkin
Feature: Agent assets

  Scenario: Each ecosystem gets its own form from one source
    Given a neutral asset source and two ecosystems
    When the assets are generated
    Then each ecosystem's form exists and carries the same instructions
    And a part that one ecosystem cannot express is reported for that ecosystem

  Scenario: Declared assets are supplied and recorded
    Given a step that declares the skill and the agent definition
    When the step's agent starts
    Then both are present where its ecosystem looks for them
    And the attempt record names both with their versions

  Scenario: An asset that fails a check is not supplied
    Given a skill that fails validation against its format specification
    When a step that declares it is evaluated
    Then no agent is started and the failing check is named

  Scenario: An asset that does not beat its baseline is not adopted
    Given an evaluation check reporting that tasks succeed no more often with the skill than without it
    When the work item that proposed the skill is judged
    Then its gate does not pass

  Scenario: Without tasks, a person's acceptance stands in for the evaluation
    Given a project with no evaluation tasks and an asset a person has accepted
    When a step that declares the asset is run
    Then the asset is supplied
    And it is reported as accepted without evaluation and due for one

  Scenario: A changed asset is no longer accepted
    Given an accepted skill
    When its content is changed without passing its checks again
    Then a step that declares it is not started

  Scenario: An agent cannot change what governs its own run
    Given a fake agent scripted to edit a skill supplied to its step and the settings that configure it
    When the diff is inspected
    Then the attempt is rejected and the reason names both paths
```
