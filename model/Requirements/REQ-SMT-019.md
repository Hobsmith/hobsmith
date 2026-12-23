---
type: Requirement
id: REQ-SMT-019
name: "An agent shall run under the containment level its profile names"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-007
verificationMethod: test
---

Hobsmith shall run each agent under the containment level named by its agent profile, which sets
the network destinations the agent can reach and the credentials and tools it is given.

1. {#enforced} Hobsmith shall enforce the network rule of the level through the sandbox, so that a destination the level does not allow cannot be reached from inside it.
2. {#gateway-only} Under a level that allows only the model gateway, no other destination shall be reachable and no model credential shall be present in the sandbox.
3. {#no-default} Hobsmith shall refuse an agent profile that names no containment level, and a work item whose task kind does not accept the profile's level.
4. {#recorded} Hobsmith shall record the containment level of each attempt and show it in the summary.

## Rationale

What an agent may do is the project's choice per profile, from a local model behind a gateway to an
open network with cloud models (ADR-SMT-007). The choice must be explicit, enforced and visible to
the reviewer.
