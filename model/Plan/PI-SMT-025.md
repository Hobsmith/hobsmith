---
type: PlanningItem
id: PI-SMT-025
name: "Scripting: machine-readable commands, script points and the script runner"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-002
  - PI-SMT-004
questions:
  - id: Q1
    text: Are a project's scripts separate commands in any language, as proposed, or should deciding scripts use an embedded deterministic language such as Starlark?
    status: answered
    answer: Separate commands in any language now, confined by the same sandbox wrap used for agents. An embedded deterministic language may be added later for deciding scripts, with the same script points and JSON shapes.
    answeredAt: 2026-12-19T10:45:54Z
  - id: Q2
    text: Which script points does the first milestone need beyond entry conditions and gap rules?
    status: answered
    answer: 'Three script points in milestone 1: gap rules, entry conditions, and a notification when something waits on a person. Workspace set-up is done by the environment''s set-up command.'
    answeredAt: 2026-12-19T10:48:01Z
---

Give every command JSON output and documented exit statuses. Define the script points and the
JSON shapes at each, and build the script runner: confinement, recorded answers, failure
handling and approval of changed scripts (ADR-SMT-020, REQ-SMT-041).

The first milestone needs the machine-readable commands and two deciding points: entry conditions
and gap rules. The remaining points follow as they are needed.

## Decided by the owner on 19 December 2026

- Scripts are separate commands in any language, confined by the sandbox wrap of PI-SMT-008. An
  embedded deterministic language may be added later for deciding scripts.
- The first milestone has three script points: gap rules, entry conditions, and a notification
  when something waits on a person. Workspace set-up is done by the environment's set-up command
  (PI-SMT-002), not by a script point.
