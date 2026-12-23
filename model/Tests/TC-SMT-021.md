---
type: TestCase
id: TC-SMT-021
name: "Verify workspace creation and isolation"
status: review
testLevel: L1
verifies:
  - REQ-SMT-021
---

## Test Procedure

Uses temporary git repositories.

```gherkin
Feature: Workspace

  Scenario: A workspace is created at the recorded commits
    Given a workspace definition with one writable and one read-only repository at given commits
    When the workspace is created
    Then each repository is checked out at exactly its commit
    And the attempt record holds both commits

  Scenario: The agent cannot change what it must not
    Given a created workspace
    When a process in the sandbox writes to the read-only repository and to Hobsmith's mirror
    Then both writes fail

  Scenario: Attempts do not share a workspace
    Given two attempts of the same work item
    When both workspaces are created
    Then a file written in one is absent from the other
```
