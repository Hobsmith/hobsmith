---
type: Requirement
id: REQ-SMT-007
name: "Hobsmith shall read a work item and its briefing from the model and claim the item before work starts"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-001
verificationMethod: test
---
When asked to run a work item, Hobsmith shall read the item and its briefing from the Syscribe
model and shall claim the item in the model before any agent starts.

Hobsmith shall refuse to start a work item that is done, is blocked by an unfinished item, or is
claimed by another actor, and shall say which.

## Rationale

The model is the system of record (ADR-SMT-001, ADR-SMT-002). A claim tells other workers the item
is taken.
