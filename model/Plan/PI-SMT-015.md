---
type: PlanningItem
id: PI-SMT-015
name: "sysmith serve: the loop across the whole plan"
status: blocked
itemType: feature
achieves:
  - REQ-SMT-026
  - REQ-SMT-027
blockedBy:
  - PI-SMT-001
---

A long-running `sysmith serve` that plans and dispatches continuously, several work items at a
time, with nested goals up to a complete product, queues per model endpoint, recovery after a crash, and a merge queue that integrates
passed work. Not broken down yet.
