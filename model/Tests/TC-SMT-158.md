---
type: TestCase
id: TC-SMT-158
name: "Verify that a skill brings its check and that its worth is counted"
status: active
testLevel: L4
verifies:
  - REQ-SMT-056
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_skill_brings_its_check_and_is_counted"
    scenario: "A skill brings its check and is counted"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent. How the counts are made is shown by
`a_skill_is_counted_with_what_became_of_the_work` in `src/worth.rs`.

```gherkin
Feature: What a skill asks for is computed, and what it is worth is counted

  Scenario: A skill brings its check and is counted
    Given a skill that names a check
    When an author who had the skill gives a result that does not pass the check
    Then the result goes back to it, and its brief names the check
    And its next result, which passes, is merged
    And `hobsmith skills` says how often the skill was given, how often the work was done again, and which skill was never given
```
