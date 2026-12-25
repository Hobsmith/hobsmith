---
type: PlanningItem
id: PI-SMT-121
name: "What git ignores is no evidence of record"
status: done
itemType: task
parent: PI-SMT-036
priority: high
achieves:
  - REQ-SMT-050
acceptance:
  - id: A1
    text: "A path that git ignores is not written into an item's evidence; the commit stands for the criterion"
evidence:
  - path: repo:src/acceptance.rs
    criterion: A1
---

In the first product an author named its build folder as evidence that the tests pass. The folder is there in the owner's checkout
and in no copy, so the model had errors in every workspace, and the check of the model protected no result from then on.

## Done

25 December 2026, with a test (`what_git_ignores_is_no_evidence_of_record`).
