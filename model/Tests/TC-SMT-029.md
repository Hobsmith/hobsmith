---
type: TestCase
id: TC-SMT-029
name: "Verify how an agent's brief is built"
status: review
testLevel: L1
verifies:
  - REQ-SMT-029
---

## Test Procedure

Uses a fake `syscribe`, a fixed template and two fake agent adapters.

```gherkin
Feature: Brief

  Scenario: The brief contains every required part
    Given a work item, a task kind definition and an instruction template
    When the brief for the first attempt is built
    Then it contains the instructions, the model's briefing, the editable and protected paths, the checks and the result file path

  Scenario: A retry brief adds the failure digest
    Given a failed first attempt
    When the brief for the second attempt is built
    Then it also contains the failure digest and the notes from the first attempt

  Scenario: The brief does not depend on the agent
    Given the same step run under two different agent adapters
    When both briefs are built
    Then their content is identical

  Scenario: The prompt version follows the template
    Given two attempts built from the same template and a third built after the template changed
    When the attempts are recorded
    Then the first two share a prompt version and the third differs
```
