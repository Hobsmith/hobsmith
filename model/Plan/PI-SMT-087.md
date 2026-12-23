---
type: PlanningItem
id: PI-SMT-087
name: "Measure whether handovers save time without costing rounds"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "Time of authors, reviews and rounds per item are compared for items with and without handover, of the same kinds, ten of each at least"
  - id: A2
    text: "ADR-SMT-044 says what was found, and the first product's setting follows it"
---

`hand_over_half` is on for the first product from 22 December 2026: items with an even number hand over at 120,000 tokens. The numbers are in the
journal and in the events `handover`, `attempt_end` and `review`.
