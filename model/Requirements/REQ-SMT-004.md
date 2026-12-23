---
type: Requirement
id: REQ-SMT-004
name: "An agent shall have the freedom its profile grants, and no power over how its work is judged"
status: approved
reqClass: stakeholder
reqDomain: system
verificationMethod: test
---

Hobsmith shall run each agent with the network access, credentials and tools that its profile
grants, which may range from a local model only to unrestricted access with cloud models.

Whatever a profile grants, an agent shall be able to change only its own workspace, shall not
exceed set limits of time and cost, and shall have no means of altering how its work is judged.

## Rationale

Hobsmith must be able to launch powerful agents, including ones that use cloud models and their own
tools; limiting every agent would cripple it. What must not vary with the trust placed in an agent
is the protection of the verdict (ADR-SMT-007).
