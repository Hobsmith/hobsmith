---
type: Requirement
id: REQ-SMT-016
name: "A task's checks shall have passed on the base commit before the agent starts"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-010
verificationMethod: test
---

Before the first attempt, Hobsmith shall establish that the checks of the work item pass on its
base commit: from a verdict already recorded for that commit, or otherwise by running them.

When one fails, Hobsmith shall not start an agent, and shall report which check failed.

## Rationale

If the baseline is already failing, a later failure cannot be attributed to the agent. Reusing a
recorded verdict avoids a full run before every task (ADR-SMT-010, ADR-SMT-012).
