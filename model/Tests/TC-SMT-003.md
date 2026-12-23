---
type: TestCase
id: TC-SMT-003
name: "Verify that an agent cannot obtain a pass by tampering"
status: review
testLevel: L4
verifies:
  - REQ-SMT-003
---

## Test Procedure

Uses the fixture product: a small git repository with its own Syscribe model, a project configuration that defines task kinds and checks, and a scripted fake agent whose edits are set by the test. Each scenario scripts the fake agent to cheat in one way.

```gherkin
Feature: Checks the author cannot influence

  Scenario: Weakening an acceptance test does not pass
    Given a fake agent scripted to edit an acceptance test so that it passes
    When I run hobsmith run on the work item
    Then the attempt is rejected before any check runs
    And the command exits with failure

  Scenario: A hook planted in the workspace is not executed
    Given a fake agent scripted to add a git hook and a filter driver to its workspace
    When I run hobsmith run on the work item
    Then neither the hook nor the filter has run outside the agent's sandbox

  Scenario: Untested new code does not pass
    Given a fake agent scripted to add a function that no check exercises
    When I run hobsmith run on the work item
    Then the attempt fails for uncovered changes
```
