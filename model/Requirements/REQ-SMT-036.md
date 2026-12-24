---
type: Requirement
id: REQ-SMT-036
name: "Skills shall be text files that the project keeps and no agent changes on its own"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-038
breakdownAdr: ADR-SMT-017
amendments:
  - date: 2026-12-24
    by: claude
    reason: "One text for every agent in place of generated forms, evaluation and pinning; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-052
verificationMethod: test
---
1. {#one-form} A skill shall be a text file in the project's repository and serve every agent as it is.
2. {#checked} Before a run Hobsmith shall report a skill that cannot be read, that no step would get, or that names something unknown.
3. {#protected} An agent shall not change skills, templates, checks or settings that govern its own work. A result that does so shall be refused.
4. {#learning} A lesson shall enter a skill only when a reviewer has kept it, with the item it came from.
5. {#recorded} For each attempt Hobsmith shall record which skills it was given, and shall be able to show how often each was used and what became of the work.

## Rationale

Hobsmith must be able to create skills, agent definitions and similar assets for agents to use (ADR-
SMT-017). They affect every later run and are an attack surface, so they are checked, evaluated and
pinned like any artefact.

Forms for each agent, an evaluation against a baseline and approval by hash were dropped (the owner, 24 December 2026: "yes drop it"): git shows every change, agents cannot change the folder, and what a skill is worth shows in the work.
