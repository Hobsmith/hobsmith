---
type: PlanningItem
id: PI-SMT-124
name: "Work for test cases without a test asks for a name that the results can find"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-052
acceptance:
  - id: A1
    text: "An item of the gap rule query `testcase-without-code` asks for the id in the test's name or a label, and says that a comment gives no result"
evidence:
  - path: repo:src/gaps.rs
    criterion: A1
---

In the first product two items wrote the tests of four test cases and named them in comments, as the words of the rule asked. The results
are read from the report of the tests, so none of the four got one, and the work of linking them was still to do.

## Done

26 December 2026. The words are those of `testcase-without-result` now.
