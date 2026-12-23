---
type: TestCase
id: TC-SMT-034
name: "Verify brief budgets, stability, declared tools, sessions and context measurements"
status: review
testLevel: L1
verifies:
  - REQ-SMT-034
---

## Test Procedure

Uses a fake `syscribe`, two agent profiles with different context budgets and a fake agent adapter that reports usage.

```gherkin
Feature: Context use

  Scenario: A brief that exceeds its budget is not started
    Given a step whose brief exceeds the share of the profile's context budget allowed for briefs
    When the step is evaluated
    Then no agent is started
    And the step is returned to planning with the sizes reported

  Scenario: The same step fits a profile with a larger budget
    Given the same step under a profile with a larger context budget
    When the step is evaluated
    Then the agent is started

  Scenario: The same inputs give the same bytes
    Given a step, a template and a model revision
    When the brief is built twice at different times
    Then the two briefs are byte-identical

  Scenario: Changing content comes last
    Given a first attempt and a retry of the same step
    When both briefs are built
    Then the retry's brief begins with the whole of the first attempt's brief
    And the failure digest and notes follow it

  Scenario: The agent can look up the model
    Given a step run under a profile that names the command-line form of model access
    When the agent starts
    Then the model is readable from its workspace
    And the brief names the work item's identifiers and the lookup commands

  Scenario: Only declared tools and assets are supplied
    Given a step that declares one tool and one skill, in a project that has several
    When the agent starts
    Then only the declared tool and skill are available to it

  Scenario: Steps do not share a session, and a session is not altered
    Given a pipeline of two steps
    When the pipeline runs
    Then the second step did not continue the first step's session
    And no session had its tools, model, working directory or containment changed

  Scenario: Context measurements are recorded
    Given an agent that reports input, output and cached tokens, peak context use and one compaction
    When the attempt is recorded
    Then the record holds those figures and the brief's size as a share of the budget
```
