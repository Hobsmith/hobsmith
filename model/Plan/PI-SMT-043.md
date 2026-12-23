---
type: PlanningItem
id: PI-SMT-043
name: "Drift items when a decision changes after its code"
status: todo
itemType: task
parent: PI-SMT-036
---

When an ADR or an interface changes after code that implements it was merged, Sysmith writes an item to align that code, so the model and the code cannot drift apart silently.

Needs an ADR (a gap rule of ADR-SMT-012 may be enough).
