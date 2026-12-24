---
type: Requirement
id: REQ-SMT-031
name: "Hobsmith shall work out the next steps towards a goal and write them into the model"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Scouts, reviews and splits make items too; every item has acceptance criteria; the commit shows the state of the model; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-035
verificationMethod: test
---
For a goal that is not complete, Hobsmith shall determine the next steps and write them into the
model as work items.

1. {#planner-and-scout} An agent, briefed with the goal and the state of the model, shall propose items of kinds the project defines.
2. {#checked} Hobsmith shall write no proposal that is invalid, names an unknown kind, lacks acceptance criteria, needs something nobody makes, contains a cycle or repeats an item, and shall say why.
3. {#gap-rules} The project shall be able to state rules that turn what a query finds missing into work items, without an agent.
4. {#from-the-work} The workflow shall be able to make items of what a review leaves open, and of an item that is too large.
5. {#origin} Each item shall say where it came from. The commit that writes it shall show the state of the model at that time.
6. {#not-twice} A gap or remark that an open item already covers shall not be written again.
7. {#approval} A planned item shall not start before its plan is approved, by a person or by the workflow, as the project says.

## Rationale

The owner gives high-level goals; the orchestrator launches agents to work out the next steps
(ADR-SMT-012). Writing them into the model makes the plan visible, reviewable and independent of
Hobsmith's own state.
