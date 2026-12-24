---
type: Requirement
id: REQ-SMT-022
name: "Hobsmith shall record every attempt in its journal"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-005
breakdownAdr: ADR-SMT-002
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Without the containment for now; with the template and the skills that were given; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-029
verificationMethod: test
---
For every attempt Hobsmith shall record:

1. {#what} the work item, the step and the attempt number;
2. {#who} the agent and its version, the model and the profile;
3. {#given} the version of the brief, its template and its skills;
4. {#outcome} the starting and resulting commits, every check with its verdict, the result, the usage as far as it is known, and where the full log is.

An attempt that ends abnormally shall be recorded too.

## Rationale

Every attempt is recorded, so runs can be explained and agents and models compared (ADR-SMT-002).

How an agent was confined is not recorded for now (the owner, 24 December 2026).
