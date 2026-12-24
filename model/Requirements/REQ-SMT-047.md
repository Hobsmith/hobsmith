---
type: Requirement
id: REQ-SMT-047
name: "Work that comes back shall be done again when it is due, for as long as its owner wants it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-036
verificationMethod: test
---

An item may say that it recurs.

1. {#due} Hobsmith shall start it when it is due, and not before.
2. {#log} Each time that it was done shall be recorded in the item with its date and its commit, and the item shall stay open.
3. {#nothing} When there was nothing to change, this shall count as done, with what the author said.
4. {#once} One result shall be recorded once.

## Rationale

Setting such an item to done ended it for good, without a word (PI-SMT-103).
