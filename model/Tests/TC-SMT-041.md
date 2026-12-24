---
type: TestCase
id: TC-SMT-041
name: "Verify that commands of the project decide, and that none that fails is a yes"
status: active
testLevel: L4
verifies:
  - REQ-SMT-041
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_command_that_does_not_end_is_stopped_and_is_no_yes"
    scenario: "A command that does not end is stopped and is no yes"
  - function: "a_tasks_answers_call_scripts_agents_and_other_tasks"
    scenario: "The answers of commands lead the work"
  - function: "a_result_that_takes_a_persons_decision_is_refused"
    scenario: "No result takes a decision that is kept for a person"
---

The tests are written in Rust and use no model and no network. That a command can be run by a program from any folder is tested in `tests/check.rs`.

```gherkin
Feature: Commands of the project

  Scenario: A command that does not end is stopped and is no yes
    Given a product with a scripted agent in the place of a model
    When the steps of `a_command_that_does_not_end_is_stopped_and_is_no_yes` are carried out
    Then every assertion of that test holds

  Scenario: The answers of commands lead the work
    Given a product with a scripted agent in the place of a model
    When the steps of `a_tasks_answers_call_scripts_agents_and_other_tasks` are carried out
    Then every assertion of that test holds

  Scenario: No result takes a decision that is kept for a person
    Given a product with a scripted agent in the place of a model
    When the steps of `a_result_that_takes_a_persons_decision_is_refused` are carried out
    Then every assertion of that test holds
```
