---
type: TestCase
id: TC-SMT-031
name: "Verify that Hobsmith works out next steps towards a goal and writes them into the model"
status: review
testLevel: L1
verifies:
  - REQ-SMT-031
---

## Test Procedure

Uses a temporary model with the real `syscribe` holding one goal, a configuration with a
planning step and one gap rule, and a fake planning agent whose proposal is set by the test.

```gherkin
Feature: Determining and writing down the work

  Scenario: A gap found by rule becomes a work item
    Given a model in which a gap rule's query matches one element
    When Hobsmith plans
    Then one work item of the rule's kind exists in the model
    And it records the goal it serves, the rule and the model revision
    And the model validates

  Scenario: Planning again writes nothing new
    Given a model that Hobsmith has already planned
    When its gap rules are applied again without the model having changed
    Then no work item is added or changed

  Scenario: A planning agent is briefed with the goal and its valid proposal is written
    Given a goal with no steps
    And a fake planning agent that proposes three linked work items
    When Hobsmith plans
    Then the agent's brief contained the goal and the state of the model
    And the three work items exist in the model under the goal, with the planning step as their origin

  Scenario: A proposal naming an undefined task kind is not written
    Given a fake planning agent that proposes a work item of a kind the project does not define
    When Hobsmith plans
    Then no proposed work item is written
    And the report names the kind

  Scenario: An invalid proposal is not written
    Given a fake planning agent that proposes work items with a dependency cycle and one duplicate of an existing item
    When Hobsmith plans
    Then no proposed work item is written
    And the reasons are reported

  Scenario: Written work waits for the approval its rule requires
    Given a project policy that planned work items need the owner's approval
    When Hobsmith plans and then decides what can start
    Then the new work item is listed as waiting on a person

  Scenario: An item without acceptance criteria is not written
    Given a fake planning agent that proposes a work item without a list of what holds when it is done
    When Hobsmith plans
    Then no proposed work item is written
    And the report says so

  Scenario: What a review leaves open becomes one item
    Given a result whose review passed with small remarks open
    When the result is merged
    Then one work item holds the remarks, and names the item whose review left them
```
