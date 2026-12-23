---
type: PlanningItem
id: PI-SMT-009
name: "Agent driving: adapter interface, brief, result file, supervision and limits"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-003
  - PI-SMT-006
  - PI-SMT-008
---

The agent adapter interface and the first adapters chosen in PI-SMT-003, over ACP or the agent's
command-line mode as the trial decides (ADR-SMT-005), a scripted fake adapter
for tests, the BriefBuilder with versioned templates, reading the result file, storing the event
stream, and stopping an agent on a time, cost or silence limit (ADR-SMT-013; REQ-SMT-020,
REQ-SMT-024, REQ-SMT-029, REQ-SMT-030, REQ-SMT-033, REQ-SMT-034).
Includes brief budgets, stable briefs and context measurements (ADR-SMT-016). Includes ecosystem definitions and capabilities
(ADR-SMT-014).

Slice 1 delivers the adapter interface and the OpenCode adapter (PI-SMT-030). This item adds the Claude
Code adapter, beginning with its trial (PI-SMT-003), and whatever the interface needs to serve
both.
