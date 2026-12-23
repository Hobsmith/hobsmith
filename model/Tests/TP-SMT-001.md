---
type: TestPlan
id: TP-SMT-001
name: "First milestone: orchestration core"
status: draft
scope: integration
demonstrates:
  - REQ-SMT-001
  - REQ-SMT-002
  - REQ-SMT-005
  - REQ-SMT-006
  - REQ-SMT-037
  - REQ-SMT-038
testCases:
  - TC-SMT-001
  - TC-SMT-002
  - TC-SMT-005
  - TC-SMT-006
  - TC-SMT-007
  - TC-SMT-008
  - TC-SMT-009
  - TC-SMT-010
  - TC-SMT-011
  - TC-SMT-012
  - TC-SMT-013
  - TC-SMT-016
  - TC-SMT-018
  - TC-SMT-020
  - TC-SMT-022
  - TC-SMT-023
  - TC-SMT-024
  - TC-SMT-025
  - TC-SMT-026
  - TC-SMT-027
  - TC-SMT-028
  - TC-SMT-029
  - TC-SMT-030
  - TC-SMT-031
  - TC-SMT-032
  - TC-SMT-033
  - TC-SMT-034
  - TC-SMT-035
  - TC-SMT-036
  - TC-SMT-037
  - TC-SMT-038
  - TC-SMT-039
  - TC-SMT-040
  - TC-SMT-041
---

## Objectives

Show that Hobsmith decides what to do next, drives agents through a project-defined pipeline and
ends at a review branch, a wait for a person or an escalation (PI-SMT-001).

## Environment

- Leaf cases (L1) run on the development machine with fakes for the agent, the model endpoint and,
  where noted, `syscribe`. They need no GPU and no model.
- End-to-end cases (L4) run against small fixture products with a scripted fake agent.
- No case calls a real model. Behaviour with real agents and models is measured by the seeded
  defect tasks (PI-SMT-013) and later by the benchmark (PI-SMT-017).

## Entry criteria

The open questions on PI-SMT-002 are answered, since the fixtures are written in that form.

## Exit criteria

Every listed test case passes on the commit proposed for the milestone.
