---
type: TestCase
id: TC-SMT-035
name: "Verify that external tools are checked at start-up and recorded"
status: review
testLevel: L1
verifies:
  - REQ-SMT-035
---

## Test Procedure

Uses stub executables that report chosen versions, and report files in JUnit, lcov and Cobertura form.

```gherkin
Feature: External tools

  Scenario: A missing or wrong-version tool stops Hobsmith at start-up
    Given a configuration that pins an external tool to a version range
    And a stub of that tool reporting a version outside the range
    When Hobsmith starts
    Then it refuses to run and the error names the tool and both versions

  Scenario: Tools in range are accepted and recorded
    Given stubs of every configured external tool reporting versions in range
    When a step runs to a verdict
    Then the attempt record lists each external tool used and its version

  Scenario: Replacing a tool is a configuration change
    Given a configuration that names a second sandbox runtime in place of the first
    When a step runs
    Then the second runtime was used
    And no other part of the configuration was changed

  Scenario: Standard report formats are read
    Given checks that write a JUnit result file and a coverage file in lcov form, then in Cobertura form
    When the checks are judged
    Then the verdicts and the coverage of changed lines are the same for both coverage forms
```
