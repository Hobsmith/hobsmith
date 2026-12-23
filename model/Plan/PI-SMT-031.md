---
type: PlanningItem
id: PI-SMT-031
name: "Slice 1: workspace, diff scope, command checks and the review branch"
status: done
itemType: task
parent: PI-SMT-026
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 24e91fb before the history was made public
---

A workspace as a local clone of one repository at a pinned commit. After the agent ends, compare
the net diff with the task kind's writable and protected paths. Establish the baseline, then run
the declared command checks on the result, with one re-run of a failed check. On a pass, put the
result on a review branch with a summary (ADR-SMT-009, ADR-SMT-010). The clean mirror, the check
sandbox and the coverage gate are milestone 2.
