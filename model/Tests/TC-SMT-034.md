---
type: TestCase
id: TC-SMT-034
name: "Verify that briefs are repeatable and that one that is too long is said to be so"
status: active
testLevel: L4
verifies:
  - REQ-SMT-034
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_brief_can_be_seen_before_it_runs_and_is_the_one_the_agent_gets"
    scenario: "The brief that is shown is the one that the agent gets"
---

The test is written in Rust and uses no model and no network. That skills give way for room is shown by the tests in `src/skills.rs`, that a session goes on
only within its step by those of `tests/drive.rs`, and what is read of the usage by those in `src/agent.rs`.

```gherkin
Feature: Briefs

  Scenario: The brief that is shown is the one that the agent gets
    Given a product with templates and skills
    When the brief of a step is shown, and then the step runs
    Then both are the same, line for line, but for the ids that are set aside at the start
    And a brief that is longer than its profile allows is said to be so
```
