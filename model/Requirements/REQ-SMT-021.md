---
type: Requirement
id: REQ-SMT-021
name: "Each attempt shall get an isolated workspace made from recorded base commits"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-009
verificationMethod: test
---
For each attempt Hobsmith shall create a workspace from a recorded set of repositories, each at
an exact commit and each marked writable or read-only.

An agent shall not be able to change a read-only repository, another attempt's workspace, or
Hobsmith's own copy of any repository.

## Rationale

A workspace is a set of pinned repositories; the first version supports a set of one (ADR-SMT-009).
