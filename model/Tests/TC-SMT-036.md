---
type: TestCase
id: TC-SMT-036
name: "Verify that skills are given, recorded and counted"
status: active
testLevel: L4
verifies:
  - REQ-SMT-036
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_skill_brings_its_check_and_is_counted"
    scenario: "A skill is given, recorded and counted"
---

The test is written in Rust and uses no model and no network. What is wrong with a skill's file, and how lessons are kept, is tested in `src/skills.rs`; that a result which changes
protected files is refused, in `src/workspace.rs`.

```gherkin
Feature: Skills

  Scenario: A skill is given, recorded and counted
    Given a skill for a kind of work, and another that no step gets
    When an item of that kind is worked on
    Then its author has the skill in its brief
    And the counts say how often it was given and how often the work was done again
    And the other is named as never given
```
