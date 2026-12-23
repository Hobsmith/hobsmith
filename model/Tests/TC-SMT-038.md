---
type: TestCase
id: TC-SMT-038
name: "Verify that Hobsmith runs on reused tools chosen by configuration"
status: review
testLevel: L4
verifies:
  - REQ-SMT-038
---

## Test Procedure

Uses the fixture product with stand-ins for an ecosystem's agent, a sandbox runtime and a model gateway, each a separate program that Hobsmith did not build.

```gherkin
Feature: Reuse of existing tools

  Scenario: A run is carried by external tools
    Given a configuration naming an external agent, sandbox runtime and model gateway
    When I run hobsmith run on a work item
    Then the agent was started through its own interface
    And the sandbox runtime and the gateway were the configured ones
    And the summary lists each external tool used and its version

  Scenario: A reused tool is replaced without changing Hobsmith
    Given the same work item and a configuration naming a different sandbox runtime and gateway
    When I run hobsmith run on the work item
    Then the command exits with success using the replacements

  Scenario: Reuse does not move the record or the verdict
    Given an external agent that keeps its own task state and reports success
    And a check that fails on the commit of record
    When I run hobsmith run on the work item
    Then the attempt is failed
    And the work item's state is the one recorded in the model

  Scenario: Every function Hobsmith implements itself has a recorded reason
    Given the list of functions Hobsmith implements where an ecosystem or existing tool offers one
    When the list is compared with the recorded exceptions in the design
    Then each has a recorded reason
```
