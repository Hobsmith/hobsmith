---
type: TestCase
id: TC-SMT-159
name: "Verify that a changed workflow is taken while an item is worked on"
status: active
testLevel: L4
verifies:
  - REQ-SMT-057
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_changed_workflow_is_taken_while_an_item_is_worked_on"
    scenario: "A step is added while the author works"
  - function: "a_profile_with_another_model_does_not_go_on_with_the_old_session"
    scenario: "A profile is given another model"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent.

```gherkin
Feature: Settings are changed while a drive runs

  Scenario: A step is added while the author works
    Given a drive with an item whose author is at work and another item that waits
    When the settings are saved with a mistake
    Then the drive says once what is wrong and goes on
    When a step between the checks and the review is saved
    Then the author finishes, and the item goes on at its next step with the new workflow
    And both items go through the new step, and no agent's work is done twice

  Scenario: A profile is given another model
    Given an author whose session runs out of time
    When its profile is given another model meanwhile
    Then its next attempt uses the new model and begins a session of its own
```
