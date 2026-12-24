---
type: Requirement
id: REQ-SMT-052
name: "Hobsmith shall show how far its checks and its reviews can be trusted"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-041
verificationMethod: test
---

A check that finds nothing is worth something only if it would have found a fault.

1. {#tests} Where the project asks for it, faults shall be planted in a result, and tests that notice too few of them shall go back to their author.
2. {#reviewer} The owner shall be able to have the reviewer tried on results with a planted fault, and to see how many it found.
3. {#repeat} A mistake that reviews find in several results shall become a check, which is proved on those results before it counts.

## Rationale

In a dry run the tests of a product noticed 14 of 20 planted faults.
