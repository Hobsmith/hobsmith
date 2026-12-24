---
type: TestCase
id: TC-SMT-050
name: "Verify REQ-SMT-050"
status: review
testLevel: L4
verifies:
  - REQ-SMT-050
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "every_criterion_needs_evidence_before_anyone_judges"
    scenario: "Every criterion needs evidence before anyone judges"
  - function: "a_result_without_what_its_item_makes_is_sent_back_before_the_review"
    scenario: "A result without what its item makes goes back before the review"
  - function: "the_workflow_changes_what_an_item_asks_without_rewording_a_criterion"
    scenario: "A criterion is not reworded"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: An item shall say what counts as done, and nobody shall judge a result before its author has answered for each of it

  Scenario: Every criterion needs evidence before anyone judges
    Given a product with a scripted agent in the place of a model
    When the steps of `every_criterion_needs_evidence_before_anyone_judges` are carried out
    Then every assertion of that test holds

  Scenario: A result without what its item makes goes back before the review
    Given a product with a scripted agent in the place of a model
    When the steps of `a_result_without_what_its_item_makes_is_sent_back_before_the_review` are carried out
    Then every assertion of that test holds

  Scenario: A criterion is not reworded
    Given a product with a scripted agent in the place of a model
    When the steps of `the_workflow_changes_what_an_item_asks_without_rewording_a_criterion` are carried out
    Then every assertion of that test holds
```
