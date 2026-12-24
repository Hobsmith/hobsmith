---
type: Requirement
id: REQ-SMT-056
name: "A project shall see what its agents are told, write each rule once, and see what it is worth"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-052
verificationMethod: test
---

Skills and templates shall be as easy to keep in order as code.

1. {#seen} The owner shall be able to see the brief of any step before it runs, with the reason for each of its parts.
2. {#once} A rule that several steps need shall have one place; author and judge shall get it from there, each in the words for their task.
3. {#taken-along} A skill shall be able to use facts of the project, so that it can serve in another one.
4. {#computed} A skill shall be able to name a check, which then belongs to the gate of what was made with it.
5. {#worth} The owner shall see how often a skill or a lesson was given and what became of the results, without a claim of its cause.

## Rationale

What a night with 23 templates and 20 skills showed (ADR-SMT-052).
