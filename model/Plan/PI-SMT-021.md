---
type: PlanningItem
id: PI-SMT-021
name: "Planning and driving a goal: planning steps, gap rules and rolling planning"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-012
questions:
  - id: Q1
    text: May work items that Sysmith writes start without a person's approval, and for which gap rules?
    status: answered
    answer: Work written by a gap rule starts at once. A planning agent's proposal waits for one approval per planning round, given by answering a question on the goal. A goal can be marked to proceed without waiting after its first round; the first round of any goal always waits.
    answeredAt: 2026-12-19T10:39:07Z
  - id: Q2
    text: 'In what form does the owner give Sysmith a high-level goal: a top-level work item, a stakeholder requirement, free text to a sysmith command, or a combination?'
    status: answered
    answer: A goal is a top-level work item in the model, marked as a goal, created by a sysmith command from the owner's text and linked to the requirements it achieves where they exist. Writing the item by hand remains possible.
    answeredAt: 2026-12-19T10:39:40Z
---

The WorkPlanner (ADR-SMT-012). `sysmith plan <goal>`: launch a planning agent briefed with the
goal and the state of the model, check its proposal, apply the project's gap rules, and write work
items with their origin, never twice. `sysmith run <goal>`: drive the written steps and plan again
as they finish, with the stops for completion, waiting on a person and no progress
(REQ-SMT-031, REQ-SMT-032).

## Decided by the owner on 19 December 2026

- Work written by a gap rule starts at once.
- A planning agent's proposal waits for one approval per planning round, given by answering a
  question that Sysmith puts on the goal.
- A goal can be marked to proceed without waiting after its first round. The first round always
  waits.
- A goal is a top-level work item marked as a goal, created by a sysmith command from the owner's
  text, and linked to the requirements it achieves where they exist.
