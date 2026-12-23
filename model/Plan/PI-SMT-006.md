---
type: PlanningItem
id: PI-SMT-006
name: "Journal: attempts and verdicts"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-004
---

The SQLite journal with versioned schema: attempt records and verdicts, each verdict tied to the
commits and model revision it judged. Sysmith starts without a journal (REQ-SMT-022, REQ-SMT-023).
