---
type: TestCase
id: TC-SMT-162
name: "Verify that the help is short and that old questions do not press"
status: active
testLevel: L4
verifies:
  - REQ-SMT-048
  - REQ-SMT-011
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_page_goes_on_when_hobsmith_is_replaced_and_shows_questions_on_finished_items"
    scenario: "A finished item has an open question"
---

The tests are written in Rust and use no model and no network. That every command stands in the help once, with one short line, is
tested in `src/main.rs` (`the_help_names_every_command_once`). That the page folds the questions was looked at in both widths.

```gherkin
Feature: What needs the owner

  Scenario: A finished item has an open question
    Given a finished item with an open question
    When the owner asks for the status
    Then the question is counted and no work is said to wait for it
    And the page gets the question with its text, marked as one of a finished item
```
