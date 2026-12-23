---
type: PlanningItem
id: PI-SMT-011
name: "Workspace for one repository, commit of record and declared checks"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-004
---

A workspace provider for a set of one repository: Sysmith's mirror, a local clone per attempt,
and the commit of record on a review branch. A check runner for declared checks (commands, checking agents and people, ADR-SMT-010), selected by
what the diff affects, run on the base commit first and then on the commit of record
(REQ-SMT-016, REQ-SMT-025). Hardening against what the agent wrote is in PI-SMT-020.
