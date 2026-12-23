---
type: TestCase
id: TC-SMT-024
name: "Verify that each interface can be swapped by configuration"
status: review
testLevel: L1
verifies:
  - REQ-SMT-024
---

## Test Procedure

Uses two fake implementations of each interface.

```gherkin
Feature: Replaceable parts

  Scenario: Each part is selected by configuration
    Given configurations that differ only in the agent adapter named
    When the same work item runs under each
    Then the adapter named in each configuration was the one started

  Scenario: Roles map to model endpoints
    Given a configuration that maps two roles to two endpoints
    When a pipeline with a step for each role runs
    Then each step's agent was given its role's endpoint

  Scenario: Swapping one part needs no change to the others
    Given a run with a fake sandbox and a fake workspace mechanism
    When the workspace mechanism is replaced by a second fake
    Then the run completes with the same verdicts
```
