---
type: Requirement
id: REQ-SMT-020
name: "Hobsmith shall enforce the limits of an attempt"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-005
verificationMethod: test
---

Hobsmith shall stop an agent, together with every process it started, when the attempt exceeds its
wall-clock limit or, where its agent profile sets one, its token or cost limit, and shall record
the attempt as having reached a limit.

## Rationale

A runaway agent must be stoppable from outside; most agents have no limit of their own
(ADR-SMT-005). A limit on tokens or cost per attempt is optional while budget limits are open
(ADR-SMT-018).
