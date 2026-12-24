---
type: Requirement
id: REQ-SMT-016
name: "A failure that was there before shall not be blamed on a result, and shall not stay unnoticed"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-010
amendments:
  - date: 2026-12-24
    by: claude
    reason: "A check is compared with the base when it fails, in place of a run before every start; the owner is told of a broken check; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-010
verificationMethod: test
---
1. {#compare} When a check fails, Hobsmith shall run it on the commit the work started from as well.
2. {#no-blame} If it fails there too, the failure shall not count against the result. The commit and the reviewer's brief shall say so.
3. {#tell} Hobsmith shall tell the owner that the check is broken in the product's branch, once until it passes again.

## Rationale

If the baseline is already failing, a later failure cannot be attributed to the agent. Reusing a
recorded verdict avoids a full run before every task (ADR-SMT-010, ADR-SMT-012).

Looking only when a check fails saves a full run before every item, and an agent can be given the repair itself. But while a check is broken on the branch it protects no result, so the owner has to hear of it (24 December 2026).
