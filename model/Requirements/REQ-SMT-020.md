---
type: Requirement
id: REQ-SMT-020
name: "Hobsmith shall stop an attempt that goes beyond its limits"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-005
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Silence and a full context are limits, tokens and cost are none; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-044
verificationMethod: test
---
1. {#time} Hobsmith shall stop an agent when the attempt exceeds the time its profile allows.
2. {#silence} Hobsmith shall stop an agent that has given no sign of life for as long as its profile allows.
3. {#whole-group} Hobsmith shall stop the processes of the agent's process group with it, and do the same when Hobsmith itself is stopped.
4. {#full-context} A profile shall be able to say how full an agent's context may get before a fresh session goes on from its handover note.
5. {#record} The attempt shall be recorded as having reached a limit, and its files shall be kept.

## Rationale

A runaway agent must be stoppable from outside; most agents have no limit of their own
(ADR-SMT-005). A limit on tokens or cost per attempt is optional while budget limits are open
(ADR-SMT-018).

No limit on tokens or cost: time and the budget of the item bound them, and not every agent says what it used. A daily limit on all work would be a requirement of its own (the owner, 24 December 2026).
