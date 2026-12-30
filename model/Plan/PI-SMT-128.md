---
type: PlanningItem
id: PI-SMT-128
name: "An item that comes closer at each review goes on past its budget"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "The count leaves out comparisons with sources, and an item whose latest review found less than the one before goes on, up to twice the budget"
evidence:
  - path: repo:src/run.rs
    criterion: A1
---

Two items of the first product asked a person for a new budget with one correction left.

## Done

30 December 2026 (ADR-SMT-054). A fact in the output says that it goes on, and why.
