---
type: TestCase
id: TC-SMT-048
name: "Verify REQ-SMT-048"
status: active
testLevel: L4
verifies:
  - REQ-SMT-048
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_plugin_runs_as_it_was_agreed_to_and_touches_only_what_it_said"
    scenario: "A plugin runs as it was agreed to and touches only what it said"
  - function: "a_mail_starts_a_task_once_and_nothing_is_sent_without_a_person"
    scenario: "Nothing is sent without a person"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Plugins shall bring events in and do things outside, within what the owner agreed to

  Scenario: A plugin runs as it was agreed to and touches only what it said
    Given a product with a scripted agent in the place of a model
    When the steps of `a_plugin_runs_as_it_was_agreed_to_and_touches_only_what_it_said` are carried out
    Then every assertion of that test holds

  Scenario: Nothing is sent without a person
    Given a product with a scripted agent in the place of a model
    When the steps of `a_mail_starts_a_task_once_and_nothing_is_sent_without_a_person` are carried out
    Then every assertion of that test holds
```
