---
type: Requirement
id: REQ-SMT-032
name: "Hobsmith shall drive a goal to completion, planning again as steps finish"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
amendments:
  - date: 2026-12-24
    by: claude
    reason: "A goal ends by a person's word when its planner says it is reached; the rest goes on beside what is stuck; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-035
  - date: 2026-12-30
    by: claude
    reason: "Small items and items that wait for a person do not hold the planner back; approved by the owner on 30 December 2026"
    kind: scope-change
    ref: ADR-SMT-054
verificationMethod: test
---
1. {#drive} Hobsmith shall run the items of a goal as they become ready, and plan again when the goal has no open item left that brings it further.
2. {#reached} The planner shall be able to say that the goal is reached, with its reasons, instead of proposing work.
3. {#a-person-closes} Hobsmith shall then ask a person, and plan nothing more for the goal until they answer. Only a person shall declare a goal reached.
4. {#sub-goals} A goal under another goal shall be planned and driven in the same way.
5. {#stuck} An item that is stuck shall not hold up the others that do not depend on it.
6. {#stop-with-a-reason} When nothing can go on, Hobsmith shall say what each item waits for, and for whom.
7. {#limit} A planning that finds no acceptable plan within its limit shall go to a person.

## Rationale

The orchestrator drives the next steps to completion, not only one of them (ADR-SMT-012). Rolling
planning needs explicit stops, or a goal that cannot be reached would be planned for ever.
