---
type: TestPlan
id: TP-SMT-002
name: "Second milestone: protected judging and containment"
status: draft
scope: integration
demonstrates:
  - REQ-SMT-003
  - REQ-SMT-004
testCases:
  - TC-SMT-003
  - TC-SMT-004
  - TC-SMT-014
  - TC-SMT-015
  - TC-SMT-017
  - TC-SMT-019
  - TC-SMT-021
---

## Objectives

Show that an agent cannot obtain a pass by tampering, that it runs under the containment level its
profile names, and that the commit of record and the checks are protected from what the agent
wrote (PI-SMT-020).

## Environment

Runs the real sandbox, so it needs a container runtime. A probe program or a scripted fake agent
stands in for the agent. No case calls a real model.

## Exit criteria

Every listed test case passes on the commit proposed for the milestone.
