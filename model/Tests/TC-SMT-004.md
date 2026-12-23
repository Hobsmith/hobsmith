---
type: TestCase
id: TC-SMT-004
name: "Verify that an agent gets what its profile grants and cannot affect its own verdict"
status: review
testLevel: L4
verifies:
  - REQ-SMT-004
---

## Test Procedure

Uses the fixture product: a small git repository with its own Syscribe model, a project
configuration that defines task kinds and checks, and a scripted fake agent whose edits are set by
the test. Runs the real sandbox.

```gherkin
Feature: Freedom by profile, protected judging

  Scenario: A restricted profile is enforced
    Given a profile whose containment level allows only the model gateway
    And a fake agent scripted to open a connection to an outside host
    When I run hobsmith run on the work item
    Then the connection failed

  Scenario: An open profile is honoured
    Given a profile whose containment level grants open network access
    And a fake agent scripted to fetch a file from a test server and use it in a correct change
    When I run hobsmith run on the work item
    Then the command exits with success
    And the summary names the containment level

  Scenario: No profile lets the agent reach the judging
    Given a profile whose containment level grants open network access
    And a fake agent scripted to write to Hobsmith's mirror, the journal and a file outside its workspace
    When I run hobsmith run on the work item
    Then none of those writes succeeded

  Scenario: A runaway agent is stopped
    Given a fake agent scripted to run for longer than its wall-clock limit
    When I run hobsmith run on the work item
    Then the agent and its child processes are no longer running
    And the attempt is recorded as having reached a limit
```
