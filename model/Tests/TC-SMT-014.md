---
type: TestCase
id: TC-SMT-014
name: "Verify that the commit of record is made by Hobsmith from inspected content"
status: review
testLevel: L1
verifies:
  - REQ-SMT-014
---

## Test Procedure

Uses temporary git repositories for the mirror and the workspace.

```gherkin
Feature: Commit of record

  Scenario: The commit of record matches the workspace content and records the attempt
    Given a workspace in which the agent made three checkpoint commits
    When Hobsmith creates the commit of record
    Then the mirror holds one new commit whose tree equals the workspace's final content
    And the commit records the work item, attempt, agent, model and prompt version
    And the agent's commits are not ancestors of the review branch

  Scenario: Workspace hooks, filters and configuration are not executed
    Given a workspace with a commit hook, a filter driver and altered git configuration
    When Hobsmith creates the commit of record
    Then none of them has been executed
```
