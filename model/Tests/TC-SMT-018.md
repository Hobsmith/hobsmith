---
type: TestCase
id: TC-SMT-018
name: "Verify independence of author and verifier"
status: active
testLevel: L1
verifies:
  - REQ-SMT-018
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_project_can_ask_that_nobody_judges_with_the_authors_model"
    scenario: "A project can ask that nobody judges with the author's model"
---

The test is written in Rust and uses no model and no network. That each judge has a session and a clean copy of its own, and that a review which
changes files does not count, is shown by the tests of the review in `tests/drive.rs`; planted faults and the proof without the change have tests there too.

```gherkin
Feature: A result is judged by someone else

  Scenario: A project can ask that nobody judges with the author's model
    Given a kind whose author and reviewer use the same model
    When the configuration is checked
    Then Hobsmith warns, and runs it
    When the project asks for another model
    Then the step is named, and nothing runs
    And the same holds for a variant of the step, and for a judge that names no model
    And with another model it runs again
```
