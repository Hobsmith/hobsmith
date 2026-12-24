---
type: Requirement
id: REQ-SMT-030
name: "Hobsmith shall take an agent's result file as a claim, and supervise the agent from outside"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-013
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Criteria answered with evidence; an incomplete result goes back; what was written before a break is kept; roles answer questions; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-038
verificationMethod: test
---
1. {#claim-only} Hobsmith shall read the outcome from a result file named in the brief, and shall judge the work itself whatever the file says.
2. {#criteria} An author shall answer each acceptance criterion with evidence, or say why it is not met. Evidence shall exist.
3. {#incomplete} A result with a missing file or a missing answer shall go back to its author, a limited number of times in a row.
4. {#broken-off} What an agent had written before it broke off shall be kept, as long as it is within what it may change.
5. {#no-verdict} A judge that gives no readable verdict shall be tried again, within a limit. Then a person shall be asked.
6. {#questions} Questions for a person shall be recorded in the model. A question for a role shall be answered by an agent of that role.
7. {#events} Hobsmith shall store what the agent reports as it arrives, count its tool activity as a sign of life, and stop it after too long a silence.

## Rationale

A file is something every coding agent can write; wording of replies is not dependable (ADR-
SMT-013).
