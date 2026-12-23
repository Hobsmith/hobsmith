---
type: PlanningItem
id: PI-SMT-007
name: "Dispatch: decide what can start, where each item stands and who is waited on"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-005
  - PI-SMT-006
questions:
  - id: Q1
    text: 'Where are Sysmith''s own model writes (claims, new work items, evidence) committed: directly on the shared branch, or on each task''s branch?'
    status: answered
    answer: 'Split by sort: coordination writes (claims, written plans, questions, waiting on a person) go directly on the shared branch; results and artefacts (evidence, done status, model changes made by the task) go on the task''s branch and arrive with the merge.'
    answeredAt: 2026-12-19T10:35:58Z
---

The Decider (ADR-SMT-012) as a pure function, with table-driven tests, and `sysmith next` to print
its output: ready items, the due step of each, and for everything else the reason and whose turn
it is. Includes entry conditions, capacity per model endpoint, deriving pipeline position from
verdicts, and waiting on a person (REQ-SMT-026, REQ-SMT-027, REQ-SMT-028).

## Decided by the owner on 19 December 2026

Sysmith's model writes are split by sort. Coordination (claims, written plans, questions, waiting
on a person) is committed directly on the shared branch. Results and artefacts (evidence, done
status, model changes made by the task) are committed on the task's branch and arrive with the
merge.
