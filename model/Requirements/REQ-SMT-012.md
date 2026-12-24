---
type: Requirement
id: REQ-SMT-012
name: "Neither Hobsmith nor an agent shall take a decision that is kept for a person"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-002
amendments:
  - date: 2026-12-24
    by: claude
    reason: "The project chooses who accepts decisions and approves plans; a result that takes a reserved decision is refused; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
1. {#always} Neither Hobsmith nor an agent shall approve a requirement or answer a question that is put to a person.
2. {#choice} The project shall say whether accepting decisions and approving plans is kept for a person. If it says nothing, both are.
3. {#refused} A result that takes a reserved decision by itself shall be refused, also when it was written straight into the files.
4. {#ask} When a person's decision is needed, Hobsmith shall record it as a question in the model, and start no item that has an open one.

## Rationale

Only a person approves requirements, accepts ADRs and answers questions. The model's agent policy
guards its own commands; Hobsmith must also behave.

An agent can also write into the files of the model, where no command refuses it; so the result itself is looked at (24 December 2026).
