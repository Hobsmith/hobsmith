---
type: Requirement
id: REQ-SMT-028
name: "Hobsmith shall wait for a person without holding up other work, and record what it waits for"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-012
verificationMethod: test
---

When a step needs a person's decision, Hobsmith shall record what is needed in the model, shall
release its claim on the work item, and shall report the item as waiting on a person.

When the person has acted in the model, Hobsmith shall find the item ready again at its next
evaluation, without any other signal.

## Rationale

A human gate is a state, not a pause. The model is where people and Hobsmith meet (ADR-SMT-012).
