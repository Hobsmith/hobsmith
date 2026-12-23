---
type: Requirement
id: REQ-SMT-036
name: "Hobsmith shall supply declared agent assets in each ecosystem's form, and shall use only assets that have passed their checks"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-038
breakdownAdr: ADR-SMT-017
verificationMethod: test
---

Hobsmith shall keep agent assets in a neutral source form, shall generate from it the form each
ecosystem needs, and shall supply to each step the assets that step declares.

1. {#generated} Hobsmith shall generate an ecosystem's form of an asset from its neutral source, and shall report any part of the asset that the ecosystem cannot express.
2. {#supplied} Hobsmith shall place the declared assets where the step's agent will find them, and shall record with the attempt each asset supplied and its version.
3. {#checked} Hobsmith shall supply an asset only when it has passed the checks its kind declares, which shall be able to include validation against a format specification, a content scan, a size budget and an evaluation against a baseline.
4. {#no-tasks} Where the project has no tasks to evaluate an asset on, Hobsmith shall accept a person's acceptance in place of the evaluation, shall record the asset as accepted without evaluation, and shall report it as due for one.
5. {#pinned} Hobsmith shall identify an asset's content by hash, and shall treat an asset whose content has changed since it was accepted as not accepted.
6. {#not-self} A step's agent shall not be able to change what governs that step: the assets supplied to it, the settings that configure its agent, the factory configuration, the checks that judge it or the scripts that decide about it; such a change shall be rejected by the diff inspection.

## Rationale

Hobsmith must be able to create skills, agent definitions and similar assets for agents to use (ADR-
SMT-017). They affect every later run and are an attack surface, so they are checked, evaluated and
pinned like any artefact.
