---
type: TestCase
id: TC-SMT-006
name: "Verify that one Hobsmith binary serves differently built products, agents and task kinds"
status: review
testLevel: L4
verifies:
  - REQ-SMT-006
---

## Test Procedure

Uses two fixture products with different languages and build commands, two fake agent adapters, and task kinds whose names appear nowhere in Hobsmith's source.

```gherkin
Feature: Not tied to language, agent or process

  Scenario: Two products in different languages run unchanged
    Given a fixture product built and tested with one toolchain
    And a second fixture product built and tested with another
    When I run hobsmith run on a work item of each
    Then both commands exit with success

  Scenario: A project-defined kind and a second agent adapter are used
    Given a project configuration that defines a task kind with an arbitrary name
    And a role mapped to a second fake agent adapter
    When I run hobsmith run on a work item of that kind
    Then the second adapter was started
    And the command exits with success
```
