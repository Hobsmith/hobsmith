---
type: PlanningItem
id: PI-SMT-023
name: "Usage tracking and the usage report"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-006
questions:
  - id: Q1
    text: May a goal run with no budget set, or must every goal have one? What default budget applies for a period?
    status: deferred
  - id: Q2
    text: Should Sysmith enforce budgets (for a period, a goal or a kind of step), and in which units, once usage from real runs is available?
    status: deferred
---

The UsageLedger (ADR-SMT-018): usage per attempt and planning round in tokens, cost, credits and
time, with unknown kept as unknown, and `sysmith usage`, the report of usage against results for a
goal and a period (REQ-SMT-039). No limits are enforced; budgets are left open.
