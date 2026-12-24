---
type: TestCase
id: TC-SMT-040
name: "Verify that a project is set up ready to use and found from below"
status: active
testLevel: L4
verifies:
  - REQ-SMT-040
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_new_project_works_with_the_agent_that_is_here"
    scenario: "A new project is ready at once, and what is there stays"
  - function: "every_command_finds_the_project_from_a_folder_below"
    scenario: "Every command finds the project from a folder below"
---

The tests are written in Rust and use no model and no network. That `init` changes no file that exists is also tested in `src/init.rs`.

```gherkin
Feature: One folder for the whole project

  Scenario: A new project is ready at once, and what is there stays
    Given an empty repository
    When the project is set up
    Then its settings are valid without an edit
    When it is set up again
    Then no file is changed

  Scenario: Every command finds the project from a folder below
    Given a project
    When any command is run in a folder below it
    Then it works on the project
    And where there is none, that is said
```
