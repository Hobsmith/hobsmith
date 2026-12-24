---
type: TestCase
id: TC-SMT-032
name: "Verify that Hobsmith drives a goal to completion with rolling planning"
status: active
testLevel: L4
verifies:
  - REQ-SMT-032
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_goal_ends_when_its_planner_says_so_and_a_person_agrees"
    scenario: "A goal ends when its planner says so and a person agrees"
  - function: "a_scout_and_a_gap_rule_find_work_and_neither_does_it_twice"
    scenario: "Work is found for a goal until nothing is left"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agents.

```gherkin
Feature: Driving a goal

  Scenario: A goal ends when its planner says so and a person agrees
    Given a goal whose items are all done
    When the planner says that it is reached, and gives no reason
    Then its answer is refused
    When it gives a reason
    Then a person is asked, and nothing is planned for the goal until they answer
    When they say what is missing
    Then the planner is told, and plans it
    When they say yes
    Then the goal is done, with their words as its evidence, and nothing more is planned for it

  Scenario: Work is found for a goal until nothing is left
    Given a goal with a scout and a gap rule
    When its items are done
    Then the scout and the rule find what is missing, and neither writes it twice
```
