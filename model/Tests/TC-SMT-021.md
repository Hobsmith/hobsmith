---
type: TestCase
id: TC-SMT-021
name: "Verify that the work is done in the place that the project chooses, and that it is cleared away"
status: active
testLevel: L4
verifies:
  - REQ-SMT-021
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "the_same_work_is_done_in_clones_in_worktrees_and_in_one_tree"
    scenario: "The same work is done in clones, in worktrees and in one tree"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agents.

```gherkin
Feature: Where the work is done

  Scenario: The same work is done in clones, in worktrees and in one tree
    Given a project that chooses one of the three
    When two items are worked on, and the first try of one breaks the model
    Then both are merged, and what broke went back to its author
    And the judge saw exactly the commit, its difference and its base
    And what was built stays in one tree, and only there
    And the owner's checkout is as it was, and the owner's hooks did not run
    And nothing is left of the finished items
```
