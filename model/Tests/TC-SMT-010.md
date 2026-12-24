---
type: TestCase
id: TC-SMT-010
name: "Verify retries, the failure digest and the early stops"
status: review
testLevel: L1
verifies:
  - REQ-SMT-010
---

## Test Procedure

Uses a fake agent adapter and a fake check runner.

```gherkin
Feature: Going on after a failure

  Scenario: An author goes on from its files, told what failed
    Given a first attempt that fails one check
    When the second attempt starts
    Then its brief contains the failing check's output
    And its files are as the first attempt left them

  Scenario: The brief carries a judge's findings
    Given a result that a judge sent back with two findings
    When the next attempt's brief is built
    Then it contains both findings

  Scenario: A step reaches its limit
    Given a step with a limit of 3 visits
    When the walk comes to it for the fourth time
    Then it goes to the step that the limit names

  Scenario: The budget is used up
    Given an item that has used its attempts or its time
    When it is to be run again
    Then no agent is started, and the owner is asked

  Scenario: An author that changes nothing
    Given an attempt that leaves the result as it was
    When the attempt ends
    Then the walk goes where the workflow says for `unchanged`

  Scenario: Work that ran out of time is continued
    Given an attempt that is cut off by its time limit with files written
    When the next attempt starts
    Then it goes on from these files, and the visit is not counted

  Scenario: A check that fails once
    Given a check that fails and passes when it is run again
    When the gate is judged
    Then the check has passed
```
