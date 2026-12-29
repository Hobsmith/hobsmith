---
type: PlanningItem
id: PI-SMT-127
name: "The completeness check sees the parts of an architecture, which have a name and no id"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "A new requirement that a PartDef without an id satisfies is not reported by `requirement-without-element`"
evidence:
  - path: repo:src/complete.rs
    criterion: A1
  - path: repo:src/gaps.rs
    criterion: A1
---

`requirement-without-element` read only elements that have an id. The parts of an architecture have names, so every new requirement was
reported as satisfied by nothing, and in the first product an author had to answer that in each round.

## Done

30 December 2026. The check reads every element of the model. The other readers still see only those with an id.
