---
type: TestCase
id: TC-SMT-045
name: "Verify REQ-SMT-045"
status: review
testLevel: L4
verifies:
  - REQ-SMT-045
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_most_pressing_item_goes_first_and_an_urgent_one_now"
    scenario: "The most pressing item goes first, and an urgent one now"
  - function: "a_task_that_needs_an_agent_goes_before_the_next_step_of_an_item"
    scenario: "A task that needs an agent goes before the next step of an item"
  - function: "the_older_item_goes_first_whatever_the_length_of_its_number"
    scenario: "Among equals the older item goes first"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall do the most pressing work first

  Scenario: The most pressing item goes first, and an urgent one now
    Given a product with a scripted agent in the place of a model
    When the steps of `the_most_pressing_item_goes_first_and_an_urgent_one_now` are carried out
    Then every assertion of that test holds

  Scenario: A task that needs an agent goes before the next step of an item
    Given a product with a scripted agent in the place of a model
    When the steps of `a_task_that_needs_an_agent_goes_before_the_next_step_of_an_item` are carried out
    Then every assertion of that test holds

  Scenario: Among equals the older item goes first
    Given a product with a scripted agent in the place of a model
    When the steps of `the_older_item_goes_first_whatever_the_length_of_its_number` are carried out
    Then every assertion of that test holds
```
