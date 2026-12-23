---
type: Requirement
id: REQ-SMT-009
name: "On success, hobsmith run shall leave a branch for review and print a summary"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-003
verificationMethod: test
---
When every gate of a work item's pipeline has passed, `hobsmith run <PI-id>` shall leave the commit
of record on a named branch for a person to review, and shall print a summary giving the branch,
the base and resulting commits, each check and its verdict, the number of attempts and the cost.

Hobsmith shall not merge or push that branch.

## Rationale

The first milestone ends at a branch a person can review (ADR-SMT-003). Merging comes with the later
merge queue.
