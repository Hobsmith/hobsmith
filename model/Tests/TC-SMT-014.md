---
type: TestCase
id: TC-SMT-014
name: "Verify that the commit of record is made by Hobsmith from inspected content"
status: active
testLevel: L4
verifies:
  - REQ-SMT-014
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_result_that_passes_only_in_its_authors_folder_goes_back"
    scenario: "What passes only in its author's folder goes back"
---

The test is written in Rust and uses no model and no network: a script takes the place of the agent. That no hook, filter or setting of
the agent runs is shown by `nothing_that_an_agent_leaves_in_its_repository_is_run` in `src/workspace.rs`.

```gherkin
Feature: The commit of record

  Scenario: What passes only in its author's folder goes back
    Given a check that needs a file which git ignores
    And an author that leaves this file in its folder
    When its checks and its review have passed
    Then the checks fail on a clean copy of the commit, and nothing is published
    And the author is told of it, and goes on in a clean folder
    And its next result, which needs no such file, is merged
```
