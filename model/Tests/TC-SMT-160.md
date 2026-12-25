---
type: TestCase
id: TC-SMT-160
name: "Verify that a newcomer is told what stands in the way"
status: active
testLevel: L4
verifies:
  - REQ-SMT-048
  - REQ-SMT-022
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_namesake_does_not_get_the_state_of_another"
    scenario: "Two projects have one name"
---

The test is written in Rust and uses no model and no network.

```gherkin
Feature: The first hour with a new project

  Scenario: Two projects have one name
    Given a project whose agents run without a sandbox
    When another project of the same name is checked
    Then the check fails and says where the first one is
    And the check of the first one passes and warns that nothing confines its agents
```
