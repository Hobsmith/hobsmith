---
type: TestCase
id: TC-SMT-025
name: "Verify that checks are commands of the project, and that a new one counts when it is proved"
status: active
testLevel: L4
verifies:
  - REQ-SMT-025
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_mistake_that_reviews_found_twice_becomes_a_check"
    scenario: "A check that an agent writes is proved before it counts"
  - function: "a_change_that_no_check_looks_at_is_named_or_sent_back"
    scenario: "A check runs for the files it is meant for"
---

The tests are written in Rust and use no model and no network. That a check is left out when no file of its component changed is also tested in `tests/checks.rs`,
and that settings which do nothing are named in `tests/check.rs`.

```gherkin
Feature: Checks are commands of the project

  Scenario: A check that an agent writes is proved before it counts
    Given a mistake that reviews found in several results
    When an agent writes a script that finds it
    Then Hobsmith runs the script on the results that had the mistake and on those where it was mended
    And only a script that tells them apart is merged and used

  Scenario: A check runs for the files it is meant for
    Given a check for one part of the project
    When a result changes files of another part
    Then the check does not look at these, and that is said
```
