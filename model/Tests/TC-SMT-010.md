---
type: TestCase
id: TC-SMT-010
name: "Verify retries, the failure digest and the early stops"
status: review
testLevel: L1
verifies:
  - REQ-SMT-010
---

## Test Procedure

Uses a fake agent adapter and a fake check runner.

```gherkin
Feature: Retry policy

  Scenario: A failed attempt is retried with a digest
    Given an attempt limit of 3 and a first attempt that fails one check
    When the second attempt starts
    Then its brief contains the failing check's output and the current diff

  Scenario: The attempt limit ends the retries
    Given an attempt limit of 3 and attempts that fail with different failures
    When the run completes
    Then exactly 3 attempts were made

  Scenario: An empty diff stops the retries
    Given an attempt that changes nothing
    When the attempt ends
    Then no further attempt is started

  Scenario: A repeated diff stops the retries
    Given a second attempt whose diff equals the first attempt's
    When the second attempt ends
    Then no further attempt is started

  Scenario: The digest carries a checking agent's findings
    Given an attempt failed by a checking agent with two findings
    When the next attempt's brief is built
    Then its digest contains both findings

  Scenario: An unreliable check does not stop the retries
    Given two attempts in a row whose only failure is a check reported as unreliable
    When Hobsmith decides what to do next
    Then the retries are not stopped for a repeated failure signature
    And neither failure is counted against the attempt limit

  Scenario: A repeated failure signature stops the retries
    Given two consecutive attempts with the same failure signature
    When the second attempt ends
    Then no further attempt is started
```
