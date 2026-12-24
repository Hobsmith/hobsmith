---
type: Requirement
id: REQ-SMT-024
name: "Agent, model, sandbox and workspace shall each be a matter of configuration"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-005
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Each can be chosen on its own; an easy start without a choice; what does not go together is said before a run; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-053
verificationMethod: test
---
1. {#each-on-its-own} A project shall be able to choose the agent, the model, the sandbox and the kind of workspace, and change one without changing the others.
2. {#per-step} Different steps of a workflow shall be able to use different agents and models.
3. {#easy-start} Without any choice, Hobsmith shall use the agent it finds on the machine, with that agent's own model.
4. {#together} Where a combination does not work, Hobsmith shall say so before a run and start nothing.

## Rationale

Agents and models change within months, and local and frontier models need different adapters (ADR-
SMT-005, ADR-SMT-006).
