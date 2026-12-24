---
type: TestCase
id: TC-SMT-042
name: "Verify REQ-SMT-042"
status: review
testLevel: L4
verifies:
  - REQ-SMT-042
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_page_shows_and_decides_for_who_has_the_token_only"
    scenario: "The page shows and decides only for who has the token"
  - function: "the_owner_decides_while_a_drive_stays"
    scenario: "A decision is applied while a drive runs"
  - function: "pause_resume_stop_and_no_decisions_by_agents"
    scenario: "An agent cannot decide for the owner"
  - function: "the_page_goes_on_when_hobsmith_is_replaced_and_shows_questions_on_finished_items"
    scenario: "The page goes on when Hobsmith is replaced by another version"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: Hobsmith shall let its owner follow the work and decide on it at any time, from the command line and on a page

  Scenario: The page shows and decides only for who has the token
    Given a product with a scripted agent in the place of a model
    When the steps of `the_page_shows_and_decides_for_who_has_the_token_only` are carried out
    Then every assertion of that test holds

  Scenario: A decision is applied while a drive runs
    Given a product with a scripted agent in the place of a model
    When the steps of `the_owner_decides_while_a_drive_stays` are carried out
    Then every assertion of that test holds

  Scenario: An agent cannot decide for the owner
    Given a product with a scripted agent in the place of a model
    When the steps of `pause_resume_stop_and_no_decisions_by_agents` are carried out
    Then every assertion of that test holds

  Scenario: The page goes on when Hobsmith is replaced by another version
    Given a product with a scripted agent in the place of a model
    When the steps of `the_page_goes_on_when_hobsmith_is_replaced_and_shows_questions_on_finished_items` are carried out
    Then every assertion of that test holds
```
