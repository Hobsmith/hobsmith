---
type: TestCase
id: TC-SMT-025
name: "Verify declared checks: commands, checking agents and people"
status: review
testLevel: L1
verifies:
  - REQ-SMT-025
---

## Test Procedure

Uses a project configuration with two components, a product-level check, and checks of all three
sorts; a fake checking agent whose verdict and findings are set by the test.

```gherkin
Feature: Declared checks

  Scenario: A declared command is run in its declared environment
    Given a check declared as an arbitrary command with an environment
    When the check runs
    Then that command was executed in that environment
    And its exit status decided the verdict

  Scenario: Only affected components are checked, then the product
    Given a diff that touches one of two components
    When the checks are selected
    Then the touched component's checks run
    And the other component's checks do not
    And the product-level check runs last

  Scenario: A checking agent sees the commit of record, under another profile
    Given a gate with a checking agent
    When the check runs
    Then the checking agent ran under a profile different from the author's, in its own session
    And it was given the commit of record and not the author's workspace

  Scenario: A checking agent can fail a gate alone
    Given a gate with a passing command check and a checking agent that reports a defect
    When the gate is judged
    Then the gate fails
    And the next attempt's brief contains the agent's findings

  Scenario: A checking agent cannot pass a gate alone
    Given a gate whose only check is a checking agent that passes
    When the pipeline is loaded
    Then it is refused, because no command or person can pass the gate

  Scenario: The working agent is told which checks it may run
    Given two checks, one declared as runnable by the working agent
    When the brief is built
    Then it lists that check and not the other

  Scenario: A failed command check is run again
    Given a command check that fails once and then passes on the same commit
    When the attempt is judged
    Then the check is reported as unreliable
    And its failure is not counted against the attempt

  Scenario: A consistently failing check fails the attempt
    Given a command check that fails twice on the same commit
    When the attempt is judged
    Then the attempt is failed

  Scenario: A new check does not judge the work that added it
    Given a work item whose result adds a check definition
    When that work item is judged
    Then the new check was not among the checks run
    And the new check is not used for other work until its approval is recorded
```
