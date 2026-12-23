---
type: PlanningItem
id: PI-SMT-065
name: "Writes outside an item's declared scope fail the attempt"
status: todo
itemType: task
parent: PI-SMT-036
---

Items declare `writes`, which Sysmith uses only to decide which items may run at once (ADR-SMT-022). Changes outside them are noted, not refused. In the first product, PI-EX-048's attempt 12 changed the arguments of a shared CMake function outside its item's purpose and broke another module's tests; PI-EX-134 and PI-EX-048 wrote files outside their `writes` (reported only by the reviewer).

A change to a path outside the item's `writes` and outside the kind's own scope should refuse the attempt with the paths named, kept for the next attempt as other refusals are. A kind may set `writes_strict = false` to keep today's behaviour.
