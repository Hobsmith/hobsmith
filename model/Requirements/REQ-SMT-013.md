---
type: Requirement
id: REQ-SMT-013
name: "Hobsmith shall reject an attempt whose diff touches paths its task kind does not allow"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-004
verificationMethod: test
---
Before any check runs, Hobsmith shall compare an attempt's net diff against the base with the
task kind's definition, and shall reject the attempt when the diff changes:

1. {#outside-allowed} a path outside the paths the kind allows;
2. {#protected} a path the kind protects, including acceptance tests and the definitions of the checks.

A rejected attempt shall count as a failed attempt, and the reason shall name the paths.

## Rationale

Agents cannot weaken the checks that judge their work. Enforcement is by Hobsmith, not by the prompt
(ADR-SMT-004).
