---
type: PlanningItem
id: PI-SMT-034
name: "Slice 1: end-to-end acceptance on the first product's goal"
status: blocked
itemType: task
parent: PI-SMT-026
blockedBy:
  - PI-SMT-032
  - PI-SMT-033
---

On the first product, from its goal PI-EX-001: a planning round proposes
the first steps of the big-picture architecture and the owner approves it; one proposed item of
the model-work kind is driven with OpenCode on the local model; the run ends in a review branch
whose model validates and whose changes stay within the kind's writable paths, or in an
escalation that says why.

Also run and record: an edit outside the writable paths (rejected), a task the agent cannot do
(escalation), a kill in mid-run (resumes). Write down what was observed about the local model:
the quality of its plan, how many attempts it needed, its context use, and anything slice 2
should change.

A hand-written draft of the same architecture is on the first product's branch
`hand-draft-architecture`, for comparison with what the planning agent proposes. It is not shown
to the agent.
