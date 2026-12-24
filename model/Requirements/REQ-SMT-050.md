---
type: Requirement
id: REQ-SMT-050
name: "An item shall say what counts as done, and nobody shall judge a result before its author has answered for each of it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-038
verificationMethod: test
---

Acceptance criteria shall be written before the work starts.

1. {#answer} The author shall answer each criterion with evidence, or say that it is not met and why.
2. {#before} A result without an answer to each, or without what the item says that it makes, shall go back before a review is spent on it.
3. {#evidence} Evidence shall be something that is there: a file, an element or a check.
4. {#fixed} Neither an author nor the workflow shall reword or remove a criterion unseen.

## Rationale

A third of the blocking findings of reviews said only that something asked for was missing.
