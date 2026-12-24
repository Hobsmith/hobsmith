---
type: TestCase
id: TC-SMT-035
name: "Verify that external tools are checked at start-up and recorded"
status: active
testLevel: L1
verifies:
  - REQ-SMT-035
sourceFile: repo:tests/check.rs
testFunctions:
  - function: "work_begins_only_with_programs_it_can_work_with_and_their_versions_are_kept"
    scenario: "Work begins only with programs it can work with, and their versions are kept"
  - function: "a_sandbox_that_does_not_work_here_is_said_before_the_first_run"
    scenario: "What is missing on this machine is said before the first run"
---

The tests are written in Rust and use no model and no network. The formats of test results are tested in `src/results.rs`.

```gherkin
Feature: The programs that Hobsmith relies on

  Scenario: Work begins only with programs it can work with, and their versions are kept
    Given a Syscribe that is too old
    When a drive is started
    Then nothing is started, and the program, the version found and the version needed are named
    Given programs that are new enough
    When a drive is started
    Then the versions of Hobsmith, Syscribe and git are recorded

  Scenario: What is missing on this machine is said before the first run
    Given a new project
    When the configuration is checked
    Then an agent that is not here and a sandbox that does not work here are named
```
