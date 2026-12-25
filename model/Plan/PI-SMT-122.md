---
type: PlanningItem
id: PI-SMT-122
name: "Results reach the test cases that name their tests in the model"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-052
acceptance:
  - id: A1
    text: "The verdict of a test counts for an active test case that names it in `testFunctions`"
  - id: A2
    text: "A draft that names its tests stays a draft when they pass, and a named test that did not run is no pass"
evidence:
  - path: repo:src/results.rs
    criterion: [A1, A2]
---

In the first product 21 test cases were linked to their tests in Syscribe's own field, and the test plans still said that none had a
result: only a test that has the id of the case in its name or a label counted.

## Done

25 December 2026, with a test (`a_test_case_may_name_its_tests_itself`).
