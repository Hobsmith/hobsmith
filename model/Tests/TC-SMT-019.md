---
type: TestCase
id: TC-SMT-019
name: "Verify that an agent runs under the containment level of its profile"
status: active
testLevel: L1
verifies:
  - REQ-SMT-019
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "a_kind_is_worked_on_only_under_the_levels_that_it_allows"
    scenario: "A kind is worked on only under the levels that it allows"
---

The test is written in Rust and uses no model and no network. The sandbox itself is tested in `src/sandbox.rs`.

```gherkin
Feature: Protection levels

  Scenario: A kind is worked on only under the levels that it allows
    Given a kind that allows one level
    When one of its steps runs a profile under another
    Then the step is named, and nothing runs
    And the same holds for a kind that may change files which allow one level only
```
