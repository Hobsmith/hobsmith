---
type: TestCase
id: TC-SMT-053
name: "Verify REQ-SMT-053"
status: review
testLevel: L4
verifies:
  - REQ-SMT-053
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "an_author_that_writes_nothing_is_told_to_and_keeps_what_it_knows"
    scenario: "An author that writes nothing is told to begin"
  - function: "a_session_that_grows_too_long_hands_over_to_a_fresh_one"
    scenario: "A session that grows too long hands over"
  - function: "an_author_that_runs_out_of_time_goes_on_before_anyone_judges"
    scenario: "An author that ran out of time goes on first"
  - function: "a_reviewer_loses_no_finding_when_it_hands_over_or_breaks_off"
    scenario: "A reviewer loses no finding"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: An agent's session shall be led so that what it learned is not lost

  Scenario: An author that writes nothing is told to begin
    Given a product with a scripted agent in the place of a model
    When the steps of `an_author_that_writes_nothing_is_told_to_and_keeps_what_it_knows` are carried out
    Then every assertion of that test holds

  Scenario: A session that grows too long hands over
    Given a product with a scripted agent in the place of a model
    When the steps of `a_session_that_grows_too_long_hands_over_to_a_fresh_one` are carried out
    Then every assertion of that test holds

  Scenario: An author that ran out of time goes on first
    Given a product with a scripted agent in the place of a model
    When the steps of `an_author_that_runs_out_of_time_goes_on_before_anyone_judges` are carried out
    Then every assertion of that test holds

  Scenario: A reviewer loses no finding
    Given a product with a scripted agent in the place of a model
    When the steps of `a_reviewer_loses_no_finding_when_it_hands_over_or_breaks_off` are carried out
    Then every assertion of that test holds
```
