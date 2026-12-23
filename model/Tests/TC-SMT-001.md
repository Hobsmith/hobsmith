---
type: TestCase
id: TC-SMT-001
name: "Verify that hobsmith run takes a goal, and a single step, to checked results end to end"
status: review
testLevel: L4
verifies:
  - REQ-SMT-001
---

## Test Procedure

Uses the fixture product: a small git repository with its own Syscribe model, a project configuration that defines task kinds and checks, and a scripted fake agent whose edits are set by the test. Runs the real workspace, sandbox, commit and check steps.

```gherkin
Feature: Work item to reviewable result

  Scenario: A goal is planned and driven to completion
    Given a fixture goal with no steps
    And a fake planning agent scripted to propose two steps of different kinds, then nothing
    And a fake agent scripted to make a correct change for each step
    When I run hobsmith run on the goal
    Then both steps exist in the model with their origin
    And each has a review branch whose checks passed
    And the goal is reported complete

  Scenario: A coding work item reaches a reviewable branch
    Given a fixture work item of a kind that edits source files
    And a fake agent scripted to make a correct change
    When I run hobsmith run on the work item
    Then the command exits with success
    And a review branch holds one commit made by Hobsmith
    And every check of the work item passed on that commit

  Scenario: A work item of a non-code kind reaches a reviewable branch
    Given a fixture work item of a kind that edits only model files
    And a fake agent scripted to add a valid model element
    When I run hobsmith run on the work item
    Then the command exits with success
    And the review branch changes only model files
```
