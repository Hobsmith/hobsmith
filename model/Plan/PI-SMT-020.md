---
type: PlanningItem
id: PI-SMT-020
name: "Milestone 2: protected judging and containment"
status: blocked
itemType: feature
achieves:
  - REQ-SMT-014
  - REQ-SMT-015
  - REQ-SMT-017
  - REQ-SMT-019
  - REQ-SMT-021
blockedBy:
  - PI-SMT-001
---

Make a pass trustworthy against an agent that tampers, and enforce what each agent profile grants:
containment levels enforced by the sandbox, a model gateway, checks in their own sandbox, import of
agent work without executing anything it wrote, read-only repositories, and the coverage gate on
changed content (ADR-SMT-007, ADR-SMT-009, ADR-SMT-010). Tested by TP-SMT-002. Not broken down yet.
