---
type: TestCase
id: TC-SMT-052
name: "Verify REQ-SMT-052"
status: active
testLevel: L4
verifies:
  - REQ-SMT-052
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "an_author_hears_once_of_the_faults_its_tests_miss"
    scenario: "An author hears of the faults that its tests miss"
  - function: "the_reviewer_is_tried_on_faults_that_the_checks_do_not_notice"
    scenario: "The reviewer is tried on planted faults"
  - function: "a_mistake_that_reviews_found_twice_becomes_a_check"
    scenario: "A mistake that was found twice becomes a check"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall show how far its checks and its reviews can be trusted

  Scenario: An author hears of the faults that its tests miss
    Given a product with a scripted agent in the place of a model
    When the steps of `an_author_hears_once_of_the_faults_its_tests_miss` are carried out
    Then every assertion of that test holds

  Scenario: The reviewer is tried on planted faults
    Given a product with a scripted agent in the place of a model
    When the steps of `the_reviewer_is_tried_on_faults_that_the_checks_do_not_notice` are carried out
    Then every assertion of that test holds

  Scenario: A mistake that was found twice becomes a check
    Given a product with a scripted agent in the place of a model
    When the steps of `a_mistake_that_reviews_found_twice_becomes_a_check` are carried out
    Then every assertion of that test holds
```
