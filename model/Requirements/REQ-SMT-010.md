---
type: Requirement
id: REQ-SMT-010
name: "Hobsmith shall retry a failed attempt with a failure digest, within limits"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-011
verificationMethod: test
---
When an attempt fails its checks, Hobsmith shall start another attempt, giving the agent a digest
of the failing checks, any checking agent's findings and the current diff, until the attempt limit of the agent profile is reached.

Hobsmith shall stop before that limit when:

1. {#empty-diff} an attempt produces an empty diff;
2. {#repeated-diff} an attempt's diff is identical to an earlier attempt's;
3. {#repeated-failure} the same failure signature occurs in two consecutive attempts.

A failure of a check reported as unreliable shall count neither as a failure signature nor
against the attempt limit.

## Rationale

Retries help up to a point; repeating an attempt that cannot succeed wastes time and money (ADR-
SMT-011).
