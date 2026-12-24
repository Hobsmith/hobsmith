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
    And the summary gives the branch, base and result commits, each check verdict, the attempt count and the usage

  Scenario: A workflow that holds leaves the product's branch alone
    Given a workflow that ends in `hobsmith:hold`, and an attempt whose checks all pass
    When the run completes
    Then the default branch is unchanged
    And no push to a remote was attempted

  Scenario: A workflow that merges merges only what passed
    Given a workflow that ends in `hobsmith:merge`
    When a result has not passed the checks that the workflow names
    Then it is neither published nor merged

  Scenario: A result that conflicts is not lost
    Given a result that conflicts with what was merged meanwhile
    When it is to be merged
    Then it goes back to its author on the moved branch, and after the limit it is held for a person
```
