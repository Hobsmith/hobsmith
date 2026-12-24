---
type: Requirement
id: REQ-SMT-045
name: "Hobsmith shall do the most pressing work first"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-035
verificationMethod: test
---

Among the work that can start, the order shall be the one that the owner needs.

1. {#priority} An item shall start before one of lower priority; what an item waits for shall be as pressing as the item.
2. {#urgent} An urgent item shall not wait for more than the current step of the one in its way, which goes on from there later.
3. {#tasks} The same shall hold for a task that waits for an agent.
4. {#order} Among equals, the older shall go first.

## Rationale

With one model on one machine, everything waits for everything; the order decides whether a person waits minutes or hours.
