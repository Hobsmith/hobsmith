---
type: TestCase
id: TC-SMT-005
name: "Verify that attempts are recorded and the project survives loss of the journal"
status: review
testLevel: L4
verifies:
  - REQ-SMT-005
---

## Test Procedure

Uses the fixture product: a small git repository with its own Syscribe model, a project configuration that defines task kinds and checks, and a scripted fake agent whose edits are set by the test.

```gherkin
Feature: Records and recovery

  Scenario: A run with a retry leaves one record per attempt
    Given a fake agent scripted to fail once and then succeed
    When I run hobsmith run on the work item
    Then the journal holds two attempts for the work item
    And the work item in the model carries the commit of record as evidence

  Scenario: Work continues after the journal is deleted
    Given a completed run of one work item
    When I delete the journal
    And I run hobsmith run on a second work item
    Then the command exits with success
```
