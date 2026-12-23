---
type: PlanningItem
id: PI-SMT-049
name: "Hold items when memory or GPU memory is short"
status: todo
itemType: task
parent: PI-SMT-036
---

Before starting an agent, check free memory and GPU memory against what its profile needs, and hold the item, without failing it, when there is not enough.

**Evidence.** On 19 December the system ran short of memory and Claude Code killed a run.

Needs an ADR (amends ADR-SMT-022).
