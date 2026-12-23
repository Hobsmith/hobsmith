---
type: TestCase
id: TC-SMT-019
name: "Verify that an agent runs under the containment level of its profile"
status: review
testLevel: L1
verifies:
  - REQ-SMT-019
---

## Test Procedure

Runs the real sandbox implementation with a probe program in place of an agent, under example
containment levels.

```gherkin
Feature: Containment levels

  Scenario: Under a gateway-only level, only the gateway is reachable
    Given a probe running under a level that allows only the model gateway
    When the probe connects to the model gateway
    Then the connection succeeds
    When the probe connects to another host by address and by name
    Then both connections fail
    And no model credential is found in the probe's environment or readable files

  Scenario: Under a listed-hosts level, exactly the listed hosts are reachable
    Given a probe running under a level that lists one host
    When the probe connects to the listed host and to an unlisted host
    Then the first connection succeeds and the second fails

  Scenario: Under an open level, the agent is given its credential and network
    Given a probe running under a level that grants open network access and a credential
    When the probe connects to an outside host and reads its credential
    Then both succeed

  Scenario: A profile without a containment level is refused
    Given an agent profile that names no containment level
    When Hobsmith loads the configuration
    Then it is refused and the error names the profile

  Scenario: A task kind can refuse a level
    Given a task kind that accepts only a gateway-only level
    And a work item of that kind assigned a profile with an open level
    When Hobsmith runs the work item
    Then no agent is started

  Scenario: The level is recorded and shown
    Given an attempt run under a listed-hosts level
    When the run completes
    Then the attempt record and the summary both name that level
```
