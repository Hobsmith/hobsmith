---
type: TestCase
id: TC-SMT-161
name: "Verify that what the review of a follow-up leaves open is said"
status: active
testLevel: L4
verifies:
  - REQ-SMT-011
  - REQ-SMT-031
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "what_the_review_of_a_follow_up_leaves_open_is_said"
    scenario: "The review of a follow-up passes with a finding"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent.

```gherkin
Feature: What a passed review leaves open

  Scenario: The review of a follow-up passes with a finding
    Given a follow-up item whose review passes with a minor finding
    When its result is merged
    Then the drive says that a finding is open
    And the history of the item shows the finding
```
