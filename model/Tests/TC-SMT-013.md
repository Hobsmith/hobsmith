---
type: TestCase
id: TC-SMT-013
name: "Verify that the diff inspector rejects disallowed paths"
status: review
testLevel: L1
verifies:
  - REQ-SMT-013
---

## Test Procedure

Uses in-memory diffs against a task kind definition with allowed and protected paths.

```gherkin
Feature: Diff inspection

  Scenario: A change outside the allowed paths is rejected
    Given a diff that changes a file outside the kind's allowed paths
    When the diff is inspected
    Then the attempt is rejected and the reason names the file
    And no check was run

  Scenario: A change to a protected path is rejected
    Given a diff that changes an acceptance test and a check definition
    When the diff is inspected
    Then the attempt is rejected and the reason names both files

  Scenario: A rename into an allowed path does not hide a protected file
    Given a diff that renames a protected file into an allowed path
    When the diff is inspected
    Then the attempt is rejected

  Scenario: A change within the allowed paths is accepted
    Given a diff that changes only allowed, unprotected files
    When the diff is inspected
    Then the attempt proceeds to the commit of record
```
