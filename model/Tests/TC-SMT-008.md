---
type: TestCase
id: TC-SMT-008
name: "Verify that task kinds come only from project configuration"
status: review
testLevel: L1
verifies:
  - REQ-SMT-008
---

## Test Procedure

The first scenario searches Hobsmith's source tree; the others use in-memory configuration.

```gherkin
Feature: Task kinds are data

  Scenario: Hobsmith's source names no task kind, role or stage
    Given the list of task kind, role and stage names used by the example configurations
    When Hobsmith's source code is searched for those names as identifiers or literals
    Then none is found

  Scenario: An undefined kind is refused
    Given a work item whose kind has no definition
    When Hobsmith runs the work item
    Then no agent is started
    And the error names the missing kind

  Scenario: The order of work follows the model's dependencies
    Given two work items of different kinds, the first blocked by the second
    When Hobsmith is asked what can start
    Then only the second is offered
```
