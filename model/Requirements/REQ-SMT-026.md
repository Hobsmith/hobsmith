---
type: Requirement
id: REQ-SMT-026
name: "Hobsmith shall determine what can be done next from the model, and say why the rest cannot"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
verificationMethod: test
---

Hobsmith shall compute the work items that can start from the model, the project's configuration
and the recorded verdicts alone, and shall give the same answer whenever those are the same.

1. {#ready} A work item shall be offered only when the model reports it ready, its task kind is defined, the kind's entry conditions hold, and an agent profile for its first step is available within the configured capacity.
2. {#reasons} For every work item that is not offered, Hobsmith shall give the reason and whose turn it is: a person, an agent or another work item.
3. {#read-only} `hobsmith next` shall print this and shall change neither the model nor the journal.

## Rationale

The orchestrator's core question is what to do now. Answering it with a pure function makes every
decision explainable and testable (ADR-SMT-012).
