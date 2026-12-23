---
type: PlanningItem
id: PI-SMT-001
name: "Milestone 1: orchestration core"
status: todo
itemType: feature
achieves:
  - REQ-SMT-041
  - REQ-SMT-040
  - REQ-SMT-039
  - REQ-SMT-034
  - REQ-SMT-035
  - REQ-SMT-036
  - REQ-SMT-033
  - REQ-SMT-032
  - REQ-SMT-007
  - REQ-SMT-008
  - REQ-SMT-009
  - REQ-SMT-010
  - REQ-SMT-011
  - REQ-SMT-012
  - REQ-SMT-013
  - REQ-SMT-016
  - REQ-SMT-018
  - REQ-SMT-020
  - REQ-SMT-022
  - REQ-SMT-023
  - REQ-SMT-024
  - REQ-SMT-025
  - REQ-SMT-026
  - REQ-SMT-027
  - REQ-SMT-028
  - REQ-SMT-029
  - REQ-SMT-030
  - REQ-SMT-031
questions:
  - id: Q1
    text: Is it acceptable that the first milestone runs agents without enforced containment and protected judging, on trusted repositories only, with both delivered in PI-SMT-020?
    status: answered
    answer: Yes, with the ecosystem's own sandbox required for every agent in milestone 1, on trusted repositories only.
    answeredAt: 2026-12-19T10:48:01Z
---

The owner gives Sysmith a high-level goal. Sysmith launches agents to work out the next steps,
writes them into the model, and drives them to completion, for one repository, one step at a time.

- `sysmith init` creates the top-level repository of a product: its model, factory configuration,
  agent assets and component manifest.
- `sysmith plan <goal>` works out the next steps towards a goal and writes them as work items.
- `sysmith next` prints what can start and why the rest cannot.
- `sysmith run <PI-id>` on a single step takes it through the pipeline its task kind defines, with
  a real agent, to a review branch, a wait for a person, or an escalation. On a goal, it plans and
  runs the steps in turn, planning again as they finish, until the goal is complete.

Sysmith reuses each ecosystem's own agent and tools, supplies agents with checked assets such as
skills, and keeps briefs short and measured (ADR-SMT-015, ADR-SMT-016, ADR-SMT-017).

Everything is driven by project configuration: no task kind, role, stage or gap rule is built in.
Tested by TP-SMT-001.

Not in this milestone: enforced containment levels, the check sandbox, the hardened import of
agent work and the coverage gate (PI-SMT-020); a daemon, parallel work and a merge queue
(PI-SMT-015); more than one repository (PI-SMT-016). Until PI-SMT-020 is done, a pass is not
protected against an agent that tampers, so this milestone is for repositories and agents the
owner trusts.

Done when every child item is done.

## Order of work

The milestone is built in two slices. Slice 1 (PI-SMT-026) is the thinnest path through the whole
loop: one goal, one local agent, one task kind, end to end. Slice 2 (PI-SMT-027) completes the rest on
top of it.
