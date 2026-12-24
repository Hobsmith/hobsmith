---
type: TestCase
id: TC-SMT-156
name: "Verify REQ-SMT-056"
status: active
testLevel: L1
verifies:
  - REQ-SMT-056
sourceFile: repo:src/skills.rs
testFunctions:
  - function: "an_author_and_a_judge_read_one_skill_each_for_their_task"
    scenario: "Author and judge get one skill, each for their task"
---

The tests are written in Rust and use no model and no network.

```gherkin
Feature: REQ-SMT-056

  Scenario: Author and judge get one skill, each for their task
    Given a product with templates and skills
    When the steps of `an_author_and_a_judge_read_one_skill_each_for_their_task` are carried out
    Then every assertion of that test holds
```
