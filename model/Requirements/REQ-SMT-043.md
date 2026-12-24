---
type: Requirement
id: REQ-SMT-043
name: "Hobsmith shall bring what its owner adds to an item to the author who works on it, and to those who judge it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-034
verificationMethod: test
---

The owner shall be able to add to a work item, or change it, while it is worked on.

1. {#in-text} A note shall become part of the item's text, with who gave it and when.
2. {#author} The author shall go on from the result so far with the changed text, at the latest after the step that is under way; where its agent takes messages while it works, a note shall reach it at once.
3. {#judges} Checks and reviews shall judge the result by the item's text as it is after the change.
4. {#whole} An edit of the item's file shall count only once it is committed.
5. {#none-lost} A note shall not be lost when it arrives while a session ends.

## Rationale

Before, each addition took a restart of the drive, and a reviewer who did not know of it would have sent back what was asked for.
