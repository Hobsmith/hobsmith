---
type: Requirement
id: REQ-SMT-024
name: "Agents, model endpoints, sandboxes and workspaces shall each be replaceable by configuration"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-005
verificationMethod: test
---
Hobsmith shall select the agent adapter, the model endpoint for each role, the sandbox and the
workspace mechanism from configuration, and shall allow each to be replaced by another
implementation of the same interface without a change to the others.

## Rationale

Agents and models change within months, and local and frontier models need different adapters (ADR-
SMT-005, ADR-SMT-006).
