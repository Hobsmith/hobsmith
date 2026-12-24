---
type: Requirement
id: REQ-SMT-055
name: "An agent shall be told what it needs by rules that the project can read and change"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-029
verificationMethod: test
---

Hobsmith shall put each brief together from the templates and skills of the project.

1. {#rules} Which skills, sections and variants an agent gets shall follow from the head of the file and the facts of the walk, by matches only.
2. {#complete} A placeholder without a value shall be an error and shall never be left in a brief.
3. {#same} The same inputs shall give the same brief, and its version shall be recorded with the attempt.
4. {#room} What does not fit into the brief shall be named in it and be within the reach of the agent.
5. {#guarded} No agent shall change a template or a skill. A lesson that an author proposes shall enter a skill only when a reviewer has kept it, with the item it came from.
6. {#checked} A template or a skill that can never be used, or that names something unknown, shall be reported before a run.

## Rationale

Written from what is built (ADR-SMT-024, ADR-SMT-029). It takes the place of the parts of REQ-SMT-036 that hold today.
