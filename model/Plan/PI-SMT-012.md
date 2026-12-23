---
type: PlanningItem
id: PI-SMT-012
name: "Run loop: attempts, retries, waiting on people, escalation and the review branch"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-007
  - PI-SMT-009
  - PI-SMT-010
  - PI-SMT-011
---

`sysmith run <PI-id>`: the Orchestrator loop over the Decider, with the attempt policy, failure
digest and early stops, recording what a person must decide, the escalation packet, evidence on
the work item, the review branch and the summary (REQ-SMT-009, REQ-SMT-010, REQ-SMT-011).
