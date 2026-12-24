---
type: Requirement
id: REQ-SMT-042
name: "Hobsmith shall let its owner follow the work and decide on it at any time, from the command line and on a page"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-040
verificationMethod: test
---

While Hobsmith works, its owner shall see what goes on and decide what is theirs to decide.

1. {#same} Every decision that the page offers shall also be there as a command, and both shall have the same effect.
2. {#at-once} A decision made while a drive runs shall be applied without ending the drive.
3. {#local} The page shall listen on this machine only, and shall answer only to who has its token.
4. {#not-agents} A command that decides for the owner shall refuse an agent that Hobsmith started.
5. {#name} A decision shall be recorded with the name of who made it, which the page cannot choose.

## Rationale

A person who has to stop the work to say something, says it too late or not at all.
