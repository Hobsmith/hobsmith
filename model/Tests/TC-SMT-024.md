---
type: TestCase
id: TC-SMT-024
name: "Verify that a project works at once with the agent that is here, and that each part can be chosen"
status: active
testLevel: L4
verifies:
  - REQ-SMT-024
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_new_project_works_with_the_agent_that_is_here"
    scenario: "A new project works with the agent that is here"
---

The test is written in Rust and uses no model and no network. That what is written for each of the six agents is right as it is, is tested in `src/agents.rs`; that the work is the same in each
kind of workspace, in `tests/drive.rs`; and what does not go together, in `tests/check.rs`.

```gherkin
Feature: Everything can be chosen, and nothing has to be

  Scenario: A new project works with the agent that is here
    Given a machine with a coding agent
    When a project is set up without a word on agents and models
    Then it is set to that agent, with the model that the agent itself takes
    And one can name another agent
    And where none is here, that is said
```
