---
type: TestCase
id: TC-SMT-015
name: "Verify where and on what the deciding checks run"
status: review
testLevel: L1
verifies:
  - REQ-SMT-015
---

## Test Procedure

Uses a fake sandbox that records what it was asked to run.

```gherkin
Feature: Check execution

  Scenario: Checks run on the commit of record in their own sandbox
    Given a commit of record
    When the checks run
    Then each check ran in a sandbox other than the agent's
    And the content checked out there is the commit of record
    And that sandbox was given no credentials and no path to the journal

  Scenario: The agent's own report does not count
    Given an agent that reports success
    And a check that fails on the commit of record
    When the attempt is judged
    Then the attempt is failed
```
