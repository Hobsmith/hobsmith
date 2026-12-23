---
type: PlanningItem
id: PI-SMT-010
name: "Task kind registry, pipelines, the independence rule and diff scope"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-004
---

Load task kinds and pipelines from configuration, refuse undefined kinds and pipelines that break
the independence rule, and inspect an attempt's diff against the kind's allowed and protected
paths (REQ-SMT-008, REQ-SMT-013, REQ-SMT-018). Tests use at least two differently shaped kinds.
