---
type: TestCase
id: TC-SMT-015
name: "Verify that checks can run confined"
status: active
testLevel: L4
verifies:
  - REQ-SMT-015
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "a_confined_check_sees_its_workspace_and_no_more"
    scenario: "A confined check sees its workspace and no more"
---

The test is written in Rust and uses no model; it runs only where the kernel can confine. What the kernel is asked for is tested in `src/confine.rs`.

```gherkin
Feature: Checks that run what an agent wrote

  Scenario: A confined check sees its workspace and no more
    Given an environment whose checks run confined
    When one of its checks builds a program in its workspace and runs it
    Then it can
    When it reads or writes a file outside, reads the variables of Hobsmith, lists the home folder or opens a connection
    Then it cannot, and it has no variable of the user's that may hold a key
    And the result of the check counts as that of any other
```
