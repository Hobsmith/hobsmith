---
type: Requirement
id: REQ-SMT-034
name: "Briefs shall be short, repeatable and point to what can be looked up"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-037
breakdownAdr: ADR-SMT-016
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Skills give way for room, a warning for the rest; tools are set for the agent; tokens only are measured; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-024
verificationMethod: test
---
1. {#room-for-skills} Skills shall take no more than their share of the brief. What does not fit shall be named and be within the agent's reach.
2. {#too-long} Hobsmith shall warn when a brief is longer than its profile allows.
3. {#same-input} The same input shall give the same brief.
4. {#look-up} The agent shall be able to read the model itself. The brief shall name the ids and commands for that.
5. {#fresh-sessions} Each step shall begin with a fresh session. Within a step a session may go on.
6. {#usage} For each attempt Hobsmith shall record input, output and cached tokens, as far as the agent reports them.

## Rationale

Results get worse as context fills, for every model, and a cached, stable prefix costs a fraction of
a changed one. Hobsmith controls what enters an agent's context and how work is cut up (ADR-SMT-016).

How full the context got is not measured: most agents do not say it, and a session that grows too full hands over to a fresh one (the owner, 24 December 2026).
