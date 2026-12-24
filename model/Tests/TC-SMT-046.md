---
type: TestCase
id: TC-SMT-046
name: "Verify REQ-SMT-046"
status: active
testLevel: L4
verifies:
  - REQ-SMT-046
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_schedule_runs_a_command_beside_the_work_and_its_failure_becomes_one_item"
    scenario: "A failing command becomes one item"
  - function: "a_tasks_answers_call_scripts_agents_and_other_tasks"
    scenario: "The answers of a task lead to scripts, agents and other tasks"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall do what the project asks for at a time, after a merge or when something happens, beside its work items

  Scenario: A failing command becomes one item
    Given a product with a scripted agent in the place of a model
    When the steps of `a_schedule_runs_a_command_beside_the_work_and_its_failure_becomes_one_item` are carried out
    Then every assertion of that test holds

  Scenario: The answers of a task lead to scripts, agents and other tasks
    Given a product with a scripted agent in the place of a model
    When the steps of `a_tasks_answers_call_scripts_agents_and_other_tasks` are carried out
    Then every assertion of that test holds
```
