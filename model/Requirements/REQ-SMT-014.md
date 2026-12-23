---
type: Requirement
id: REQ-SMT-014
name: "Hobsmith shall create the commit of record itself, in a repository the agent cannot write"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-009
verificationMethod: test
---
Hobsmith shall create the commit that is checked and reviewed in its own clean repository, from
the final content of the agent's workspace, and shall record on it the work item, the attempt, the
agent, the model and the prompt version.

While doing so, Hobsmith shall not execute any hook, filter or configuration taken from the agent's
workspace. An agent's own commits shall not become the reviewed branch.

## Rationale

Agents may checkpoint; the commit that is judged must be exactly what Hobsmith built from inspected
content (ADR-SMT-009).
