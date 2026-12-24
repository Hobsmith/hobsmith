---
type: TestCase
id: TC-SMT-039
name: "Verify the recording of usage and the usage report"
status: active
testLevel: L1
verifies:
  - REQ-SMT-039
sourceFile: repo:src/journal.rs
testFunctions:
  - function: "what_was_used_is_summed_and_what_is_unknown_is_no_zero"
    scenario: "What was used is summed, and what is unknown is no zero"
---

The test is written in Rust, with a journal of its own. What is read of each agent's own words is tested in `src/agent.rs`.

```gherkin
Feature: Usage

  Scenario: What was used is summed, and what is unknown is no zero
    Given attempts that report all, a part or nothing of what they used
    When the usage is shown
    Then it is summed by profile, model and kind of work
    And what was not reported is said to be unknown
    And what went into attempts that did not finish is said beside it
```
