---
type: TestCase
id: TC-SMT-030
name: "Verify the result file and supervision of a run"
status: active
testLevel: L4
verifies:
  - REQ-SMT-030
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "every_criterion_needs_evidence_before_anyone_judges"
    scenario: "Every criterion needs evidence before anyone judges"
  - function: "a_blocked_author_keeps_what_it_did"
    scenario: "A blocked author keeps what it did"
  - function: "a_reviewer_loses_no_finding_when_it_hands_over_or_breaks_off"
    scenario: "A reviewer that breaks off loses no finding"
  - function: "a_finding_may_stay_as_it_is_when_its_author_says_why"
    scenario: "A finding may stay as it is when its author says why"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent.

```gherkin
Feature: The result file is a claim

  Scenario: Every criterion needs evidence before anyone judges
    Given a product with a scripted agent in the place of a model
    When the steps of `every_criterion_needs_evidence_before_anyone_judges` are carried out
    Then every assertion of that test holds

  Scenario: A blocked author keeps what it did
    Given a product with a scripted agent in the place of a model
    When the steps of `a_blocked_author_keeps_what_it_did` are carried out
    Then every assertion of that test holds

  Scenario: A reviewer that breaks off loses no finding
    Given a product with a scripted agent in the place of a model
    When the steps of `a_reviewer_loses_no_finding_when_it_hands_over_or_breaks_off` are carried out
    Then every assertion of that test holds

  Scenario: A finding may stay as it is when its author says why
    Given a follow-up item for the open findings of a review that passed
    When its author changes nothing and answers no finding
    Then the item is not done
    When its author changes nothing and says for each finding why it stays
    Then the item is done, with the reasons in its evidence
```
