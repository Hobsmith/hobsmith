---
type: TestCase
id: TC-SMT-030
name: "Verify the result file and supervision of a run"
status: review
testLevel: L1
verifies:
  - REQ-SMT-030
---

## Test Procedure

Uses a stub agent process that writes a chosen result file and emits events on a schedule.

```gherkin
Feature: Outcome and supervision

  Scenario: A blocked result ends the attempt with its reason
    Given a stub agent that writes a result file saying blocked with a reason
    When the attempt ends
    Then the attempt is classified as blocked with that reason

  Scenario: Questions reach the model
    Given a stub agent whose result file contains a question for a person
    When the attempt ends
    Then the question is recorded on the work item

  Scenario: The result file is only a claim
    Given a stub agent that writes finished while a check fails
    When the attempt is judged
    Then the attempt is failed

  Scenario: A missing or malformed result file is tolerated after a normal exit
    Given a stub agent that exits normally and writes no result file, or one that cannot be parsed
    When the attempt ends
    Then the workspace is judged as if the agent had finished

  Scenario: A missing result file after an abnormal exit is an agent error
    Given a stub agent that exits abnormally and writes no result file
    When the attempt ends
    Then the attempt is recorded as an agent error
    And the workspace is not judged

  Scenario: A checking or planning step with no result fails
    Given a stub checking agent that exits normally and writes no result
    When the step ends
    Then the step is recorded as failed and no verdict is taken from it

  Scenario: An agent busy in a long tool run is not stopped as silent
    Given a stub agent that reports tool activity but no other event for longer than the configured time
    When the time passes
    Then the agent is not stopped

  Scenario: A silent agent is stopped
    Given a stub agent that emits no event for longer than the configured time
    When that time passes
    Then the agent is stopped
    And the stored event stream holds every event emitted before it
```
