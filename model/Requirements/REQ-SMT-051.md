---
type: Requirement
id: REQ-SMT-051
name: "What is merged shall have been checked together with what was merged before it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-039
verificationMethod: test
---

Two results that are right each by itself shall not break the product together.

1. {#together} When the product has changed since a result was checked, the checks shall run on both together before the merge.
2. {#back} A result that conflicts, or breaks a check together with the rest, shall go back to its author with both in its workspace.
3. {#clean} The merge shall not touch what the owner has open in the checkout, and shall say which files are in its way.

## Rationale

With several items under way, each is checked against a product that is gone when it is merged.
