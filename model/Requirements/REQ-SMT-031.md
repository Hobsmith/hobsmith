---
type: Requirement
id: REQ-SMT-031
name: "Hobsmith shall work out the next steps towards a goal and write them into the model"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
verificationMethod: test
---

For a goal that is not complete, Hobsmith shall determine the next steps and shall write them into
the model as work items.

1. {#planning-step} Hobsmith shall launch an agent, briefed with the goal and the current state of the model, to propose the next steps as work items of task kinds the project defines.
2. {#checked} Hobsmith shall write only a proposal that is valid in the model, is linked to the goal, names only defined task kinds, introduces no dependency cycle and duplicates no existing work item, and shall report why a proposal was not written.
3. {#gap-rules} Hobsmith shall also apply gap rules declared by the project, each a query over the state of the model and the kind of work item to write when it matches. Hobsmith's code shall contain no gap rule.
4. {#provenance} Each work item Hobsmith writes shall record the goal it serves, the planning step or gap rule that produced it, and the model revision it was derived from.
5. {#once} Planning again on an unchanged model shall write nothing.
6. {#gate} A work item Hobsmith writes shall not start before the approval the project's policy requires for it, if any.

## Rationale

The owner gives high-level goals; the orchestrator launches agents to work out the next steps
(ADR-SMT-012). Writing them into the model makes the plan visible, reviewable and independent of
Hobsmith's own state.
