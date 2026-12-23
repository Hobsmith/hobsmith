---
type: TestCase
id: TC-SMT-027
name: "Verify that pipeline position is derived from verdicts"
status: review
testLevel: L1
verifies:
  - REQ-SMT-027
---

## Test Procedure

Uses a three-step pipeline, a fake agent adapter and a temporary journal.

```gherkin
Feature: Derived progress

  Scenario: The first step without a passing verdict is due
    Given a work item whose first step has a passing verdict and whose second has none
    When the decision is computed
    Then the second step is due

  Scenario: An interrupted run resumes without repeating passed steps
    Given a run stopped after its first step passed
    When the run is started again
    Then the first step's agent is not started again
    And the run continues at the second step

  Scenario: A verdict stops counting when its inputs change
    Given a work item whose first step has a passing verdict
    When the content that verdict judged is changed
    Then the first step is due again
```
