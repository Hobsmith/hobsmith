---
type: PlanningItem
id: PI-SMT-063
name: "Planning and its review check each item against existing tests and accepted decisions"
status: todo
itemType: task
parent: PI-SMT-036
---

Two items of the first product failed on what was around them, not on their own work. PI-EX-051 failed twice on a test of an earlier item that expected `import` to be unfinished; the item did not say to change it. PI-EX-048 asked for the address sanitizer in tests that switch task contexts, while ADR-EX-005 exempts them and ADR-EX-062 left it open; one attempt spent its whole time on it.

The planning brief should list, for each component an item writes, the tests whose names or text mention what the item changes, and the accepted decisions that the item touches. The planner names in each item the existing tests it makes wrong and the decisions it relies on. The plan reviewer checks that an item does not contradict an accepted decision and that a changed behaviour names the tests to change.

Partly built with ADR-SMT-034: an item lists what must exist (`needs`), Sysmith checks it, and the planner and the plan reviewer are told to open what it builds on. Still open: the existing tests an item makes wrong.
