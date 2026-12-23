---
type: TestCase
id: TC-SMT-017
name: "Verify the coverage gate on changed content"
status: review
testLevel: L1
verifies:
  - REQ-SMT-017
---

## Test Procedure

Uses coverage reports in lcov and Cobertura form with in-memory diffs.

```gherkin
Feature: Coverage of changes

  Scenario: A changed line that no check covers fails the attempt
    Given a diff that adds lines a coverage report marks as not executed
    When coverage is judged
    Then the attempt fails and the uncovered lines are listed

  Scenario: Fully covered changes pass
    Given a diff whose added lines are all marked as executed
    When coverage is judged
    Then the coverage gate passes

  Scenario: A recorded waiver lets uncovered changes through
    Given uncovered changed lines and a waiver with a reason for them
    When coverage is judged
    Then the coverage gate passes
    And the summary shows the waiver and its reason

  Scenario: A model artefact that nothing verifies is uncovered
    Given an attempt that adds a requirement with no test case to the model
    When coverage is judged
    Then the attempt fails and names the requirement

  Scenario: A missing or empty report fails
    Given a check that should produce a coverage report and produces none
    When coverage is judged
    Then the attempt fails
```
