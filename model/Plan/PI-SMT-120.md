---
type: PlanningItem
id: PI-SMT-120
name: "The reviewers of texts can be tried too"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-052
acceptance:
  - id: A1
    text: "A trial can plant its fault in a text for readers, outside listings and code"
  - id: A2
    text: "The owner can say which step of the workflow is tried and in which files the fault may be, and the report keeps the steps apart"
evidence:
  - path: repo:src/trial.rs
    criterion: [A1, A2]
  - path: repo:defaults/guide/files.md
    criterion: A2
---

`hobsmith trial` knew faults of code and of the model only, and took the first judge of a kind by its name: for a web page, the one
that looks at pictures.

## Done

25 December 2026. A number off by one, or a statement turned round ("can", "cannot"; "before", "after"). `--step` and `--in` choose.
The first trial on the press office: "always in your own checkout" instead of "never" was caught and called blocking.
