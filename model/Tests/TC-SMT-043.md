---
type: TestCase
id: TC-SMT-043
name: "Verify REQ-SMT-043"
status: active
testLevel: L4
verifies:
  - REQ-SMT-043
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_note_reaches_an_item_that_is_worked_on"
    scenario: "A note reaches the author after the step and the reviewer with the result"
  - function: "a_note_reaches_an_agent_that_takes_messages_while_it_works"
    scenario: "A note reaches an agent while it works"
  - function: "an_edit_of_the_text_counts_when_it_is_committed"
    scenario: "A half-written edit does not count"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall bring what its owner adds to an item to the author who works on it, and to those who judge it

  Scenario: A note reaches the author after the step and the reviewer with the result
    Given a product with a scripted agent in the place of a model
    When the steps of `a_note_reaches_an_item_that_is_worked_on` are carried out
    Then every assertion of that test holds

  Scenario: A note reaches an agent while it works
    Given a product with a scripted agent in the place of a model
    When the steps of `a_note_reaches_an_agent_that_takes_messages_while_it_works` are carried out
    Then every assertion of that test holds

  Scenario: A half-written edit does not count
    Given a product with a scripted agent in the place of a model
    When the steps of `an_edit_of_the_text_counts_when_it_is_committed` are carried out
    Then every assertion of that test holds
```
