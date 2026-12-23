---
type: TestCase
id: TC-SMT-016
name: "Verify the baseline check on the base commit"
status: review
testLevel: L1
verifies:
  - REQ-SMT-016
---

## Test Procedure

Uses a fake check runner.

```gherkin
Feature: Baseline

  Scenario: A failing baseline prevents the agent from starting
    Given a work item whose check fails on the base commit
    When Hobsmith runs the work item
    Then no agent is started
    And the report names the failing check

  Scenario: A recorded baseline verdict is reused
    Given a base commit for which passing verdicts of the same checks are already recorded
    When Hobsmith runs the work item
    Then the checks are not run again on the base commit
    And the agent is started

  Scenario: A passing baseline lets the attempt start
    Given a work item whose checks pass on the base commit
    When Hobsmith runs the work item
    Then the agent is started after the baseline run
```
