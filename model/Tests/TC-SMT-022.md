---
type: TestCase
id: TC-SMT-022
name: "Verify the content of an attempt record"
status: review
testLevel: L1
verifies:
  - REQ-SMT-022
---

## Test Procedure

Uses a temporary journal and a fake agent adapter.

```gherkin
Feature: Journal

  Scenario: A finished attempt is fully recorded
    Given an attempt that runs to a verdict
    When the journal is read
    Then the record gives the work item, step and attempt number
    And the agent, its version, the model and the prompt version
    And the base commits, result commits and each check verdict
    And the result, the usage as far as it is known and the log location
    And the template and the skills that were given

  Scenario: An attempt that ends abnormally is still recorded
    Given an attempt whose agent process is killed
    When the journal is read
    Then a record exists with the result classified as an agent or infrastructure error
```
