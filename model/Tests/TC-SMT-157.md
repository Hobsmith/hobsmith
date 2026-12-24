---
type: TestCase
id: TC-SMT-157
name: "Verify that parts and words of the project are put into templates and skills"
status: active
testLevel: L1
verifies:
  - REQ-SMT-056
sourceFile: repo:src/brief.rs
testFunctions:
  - function: "parts_and_facts_are_put_in_before_the_rest"
    scenario: "Parts and words of the project are put in, and what is missing is refused"
---

The test is written in Rust and uses no model and no network. That a skill gets them, and that `hobsmith check` says what is missing, is shown by
`the_brief_can_be_seen_before_it_runs_and_is_the_one_the_agent_gets` in `tests/drive.rs`.

```gherkin
Feature: Templates and skills from parts

  Scenario: Parts and words of the project are put in, and what is missing is refused
    Given a template that names a part, and a part that names a word of the project
    When the template is put together
    Then the part and the word stand in it, and the other placeholders are left for the step
    And a part that is missing or holds another part, and an unknown word, are refused
```
