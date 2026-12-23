---
type: TestCase
id: TC-SMT-009
name: "Verify the review branch and the summary on success"
status: review
testLevel: L1
verifies:
  - REQ-SMT-009
---

## Test Procedure

Uses a temporary git repository and a fake check runner.

```gherkin
Feature: Success output

  Scenario: A passing run leaves a branch and prints a summary
    Given an attempt whose checks all pass
    When the run completes
    Then a named review branch points at the commit of record
    And the summary gives the branch, base and result commits, each check verdict, the attempt count and the cost

  Scenario: Nothing is merged or pushed
    Given an attempt whose checks all pass
    When the run completes
    Then the default branch is unchanged
    And no push was attempted
```
