---
type: PlanningItem
id: PI-SMT-032
name: "Slice 1: a goal, one planning round and the owner's approval"
status: done
itemType: task
parent: PI-SMT-026
blockedBy:
  - PI-SMT-035
  - PI-SMT-029
  - PI-SMT-030
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # fcd5583 before the history was made public
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # d3f417d before the history was made public
---

`sysmith goal "<text>"` creates a goal in the model. `sysmith plan` launches a planning agent for
it, checks the proposal (valid, linked to the goal, of a defined kind, no cycle, no duplicate),
writes the work items as one change and puts one approval question on the goal. Nothing starts
until the owner answers it (ADR-SMT-012). One round only; planning again, nested goals and gap
rules are slice 2.

## Rolling planning, brought forward from slice 2 (19 December 2026)

Driving the first product showed one round is too little: the first code item rested only on ADRs
already accepted, yet nothing could plan it until the whole first round was done. A goal can now
be planned again whenever no earlier plan of it waits for approval. The planner is shown the items
already under the goal (`{{existing}}` in the template) and may make new items depend on them by
id. The owner's standing direction to change the design when the run shows a need covers this; it
touches ADR-SMT-012 only in that planning is repeated, which that ADR already allows.
