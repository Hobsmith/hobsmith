---
type: Requirement
id: REQ-SMT-027
name: "Hobsmith shall derive a work item's place in its pipeline from recorded verdicts"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
verificationMethod: test
---

Hobsmith shall treat as due the first step of a work item's pipeline whose gate has no passing
verdict for the item's current inputs, and shall hold no other record of the item's progress.

1. {#resume} When a run is interrupted and started again, Hobsmith shall continue at the due step and shall not repeat a step whose verdict still applies.
2. {#invalidate} A verdict shall stop counting when the commits or the model content it judged have changed.

## Rationale

Derived state cannot drift from a model that people also edit, and makes a restart the same as a
normal step (ADR-SMT-012).
