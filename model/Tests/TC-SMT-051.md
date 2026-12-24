---
type: TestCase
id: TC-SMT-051
name: "Verify REQ-SMT-051"
status: review
testLevel: L4
verifies:
  - REQ-SMT-051
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "two_results_that_are_each_right_do_not_break_the_branch_together"
    scenario: "Two results that are each right do not break the branch together"
  - function: "a_result_that_conflicts_goes_back_to_its_author_on_the_moved_branch"
    scenario: "A result that conflicts goes back to its author"
  - function: "results_that_go_together_are_merged_as_they_were_checked"
    scenario: "Results are merged as they were checked"
  - function: "a_file_of_the_owners_in_the_checkout_disturbs_nothing"
    scenario: "A file of the owner's in the checkout disturbs nothing"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: What is merged shall have been checked together with what was merged before it

  Scenario: Two results that are each right do not break the branch together
    Given a product with a scripted agent in the place of a model
    When the steps of `two_results_that_are_each_right_do_not_break_the_branch_together` are carried out
    Then every assertion of that test holds

  Scenario: A result that conflicts goes back to its author
    Given a product with a scripted agent in the place of a model
    When the steps of `a_result_that_conflicts_goes_back_to_its_author_on_the_moved_branch` are carried out
    Then every assertion of that test holds

  Scenario: Results are merged as they were checked
    Given a product with a scripted agent in the place of a model
    When the steps of `results_that_go_together_are_merged_as_they_were_checked` are carried out
    Then every assertion of that test holds

  Scenario: A file of the owner's in the checkout disturbs nothing
    Given a product with a scripted agent in the place of a model
    When the steps of `a_file_of_the_owners_in_the_checkout_disturbs_nothing` are carried out
    Then every assertion of that test holds
```
