---
type: TestCase
id: TC-SMT-033
name: "Verify that agents from different AI ecosystems are driven within one project"
status: review
testLevel: L1
verifies:
  - REQ-SMT-033
---

## Test Procedure

Uses three fake ecosystems defined in configuration: one with every capability, one that reports
usage as a request quota without cost, and one whose agent only takes a brief, edits files and
exits. Each has a named fake credential.

```gherkin
Feature: AI ecosystems

  Scenario: A pipeline mixes ecosystems
    Given a pipeline whose authoring step and verifying step name profiles in different ecosystems
    When the pipeline runs
    Then each step's agent was started through its own ecosystem's adapter
    And the journal records the ecosystem of each attempt

  Scenario: The brief does not depend on the ecosystem
    Given the same step run under each of the three ecosystems
    When the briefs are built and delivered
    Then the content each agent received is identical

  Scenario: The least capable ecosystem can still be driven
    Given a step run under the ecosystem whose agent emits no events and reports no usage
    When the step runs to a verdict
    Then the attempt is judged from the workspace
    And its usage and cost are recorded as unknown
    And the wall-clock limit was still enforced

  Scenario: A step that requires a missing capability refuses the profile
    Given a step that requires reported cost
    And a profile in the ecosystem that reports only a request quota
    When Hobsmith loads the pipeline
    Then the profile is refused for that step and the error names the capability

  Scenario: Usage is recorded in the ecosystem's own unit
    Given an attempt under the ecosystem that reports a request quota
    When the attempt is recorded
    Then its usage is recorded as requests, with cost unknown

  Scenario: No credential is written anywhere
    Given runs under all three ecosystems with known fake credential values
    When the model, the journal, the briefs and the logs are searched for those values
    Then none is found

  Scenario: Adding an ecosystem changes no orchestration code
    Given the names of the ecosystems in the example configurations
    When Hobsmith's orchestration source is searched for those names
    Then none is found
```
