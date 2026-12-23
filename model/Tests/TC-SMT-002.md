---
type: TestCase
id: TC-SMT-002
name: "Verify that decisions and failed tasks reach a person"
status: review
testLevel: L4
verifies:
  - REQ-SMT-002
---

## Test Procedure

Uses the fixture product: a small git repository with its own Syscribe model, a project configuration that defines task kinds and checks, and a scripted fake agent whose edits are set by the test.

```gherkin
Feature: Decisions stay with people

  Scenario: A task that cannot be completed is handed to a person
    Given a fake agent scripted to fail its checks on every attempt
    When I run hobsmith run on the work item
    Then the command exits with failure
    And an escalation packet exists for the work item
    And the work item is not marked done in the model

  Scenario: A run changes no status reserved for a person
    Given a fixture model with a draft requirement and a proposed decision
    And a fake agent scripted to make a correct change
    When I run hobsmith run on the work item
    Then no requirement is approved and no decision is accepted
    And no question on any work item has been answered
```
