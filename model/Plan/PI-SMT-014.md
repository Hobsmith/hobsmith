---
type: PlanningItem
id: PI-SMT-014
name: "Test author and reviewer roles on a second model"
status: blocked
itemType: feature
achieves:
  - REQ-SMT-018
blockedBy:
  - PI-SMT-001
questions:
  - id: Q1
    text: When acceptance tests are hidden from the coding agent, may their failures be fed back to it on a retry, given that this reveals them over several attempts?
    status: deferred
---

Pipelines in which acceptance tests are written, and results reviewed, by an agent profile other
than the author's (ADR-SMT-006), including the first deployment's second GPU. Not broken down yet.
