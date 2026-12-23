---
type: Requirement
id: REQ-SMT-011
name: "Hobsmith shall hand a task to a person when attempts end without a pass"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-011
verificationMethod: test
---
When the attempts for a work item end without a pass, or the agent declares the task blocked,
Hobsmith shall stop, shall leave the model valid with the item not marked done, shall exit with a
failure status, and shall produce an escalation packet containing each attempt's diff, its failing
checks, the agent's stated reason if any, and the usage recorded for them.

## Rationale

After a set number of failed attempts the task goes to a person (ADR-SMT-011). An explicit way to
say a task is impossible reduces cheating.
