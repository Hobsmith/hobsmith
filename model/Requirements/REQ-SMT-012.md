---
type: Requirement
id: REQ-SMT-012
name: "Hobsmith shall not take decisions reserved for a person"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-002
verificationMethod: test
---
Hobsmith shall not approve a requirement, accept a decision or answer a question recorded on a
work item, and shall not start a work item that has an open question.

When Hobsmith or an agent needs a decision, Hobsmith shall record it as a question on the work item
in the model.

## Rationale

Only a person approves requirements, accepts ADRs and answers questions. The model's agent policy
guards its own commands; Hobsmith must also behave.
