---
type: TestCase
id: TC-SMT-017
name: "Verify that a change which no check looks at is named or sent back"
status: active
testLevel: L4
verifies:
  - REQ-SMT-017
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_change_that_no_check_looks_at_is_named_or_sent_back"
    scenario: "A change that no check looks at is named or sent back"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent. That planted faults go back to the author is shown by
`an_author_hears_once_of_the_faults_its_tests_miss`.

```gherkin
Feature: What no check looks at

  Scenario: A change that no check looks at is named or sent back
    Given a kind whose only check looks at the model
    When a result also changes a document
    Then the document is named to the reviewer and in the commit
    Given a project that wants every change looked at
    When another result changes a document
    Then it goes back to its author, who gives a reason
    And the reason reaches the reviewer
    And work that has no command check at all has nothing to report
```
