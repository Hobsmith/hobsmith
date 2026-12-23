---
type: Requirement
id: REQ-SMT-015
name: "Checks shall run outside the agent's sandbox, in a sandbox of their own, on the commit of record"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-007
verificationMethod: test
---
Hobsmith shall run the checks that decide a result itself, on the commit of record, outside the
agent's sandbox and inside a separate sandbox that holds no credentials and has no access to
Hobsmith's own state.

Only the verdicts of that run shall count. A result the agent reports shall not.

## Rationale

Checks execute code the agent wrote, so they need containment too (ADR-SMT-007).
