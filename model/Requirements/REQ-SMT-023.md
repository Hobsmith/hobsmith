---
type: Requirement
id: REQ-SMT-023
name: "A passing result's evidence shall be recorded in the model, and Hobsmith shall work without its journal"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-005
breakdownAdr: ADR-SMT-002
verificationMethod: test
---
When a work item's result passes, Hobsmith shall record the commit of record and the check
results as evidence on the work item in the model.

With its journal deleted, Hobsmith shall still be able to run any work item that is not done.

## Rationale

Losing the journal loses history, not the project (ADR-SMT-002).
