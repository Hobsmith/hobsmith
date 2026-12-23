---
type: Requirement
id: REQ-SMT-032
name: "Hobsmith shall drive a goal to completion, planning again as steps finish"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
verificationMethod: test
---

When asked to run a goal, Hobsmith shall run its written steps as they become ready, and shall
plan again when they are finished, until the goal is complete.

1. {#nested} Where a planning step proposes sub-goals, Hobsmith shall plan and drive each sub-goal in the same way, and shall treat the goal as complete only when its sub-goals are.
2. {#replan} Hobsmith shall plan again when every written step of the goal is done, when a step is escalated, and when the goal has been changed in the model.
3. {#complete} Hobsmith shall treat a goal as finished only when the model reports its work done and a planning step proposes nothing further. It shall then report a top-level goal as awaiting a person's confirmation, and as complete once that is given, unless the project's configuration says no confirmation is needed. It shall not mark anything that the project reserves for a person.
4. {#stops} Hobsmith shall stop driving a goal, and say why, when every remaining step waits on a person, or when a step is escalated and planning offers no other way forward.
5. {#progress} A planning round that writes no new work item while the goal is not complete shall count against a configured limit of such rounds, after which the goal goes to a person.

## Rationale

The orchestrator drives the next steps to completion, not only one of them (ADR-SMT-012). Rolling
planning needs explicit stops, or a goal that cannot be reached would be planned for ever.
