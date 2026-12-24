---
type: Requirement
id: REQ-SMT-044
name: "Hobsmith shall lose no work when it is stopped, and shall go on where it was"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-005
breakdownAdr: ADR-SMT-034
verificationMethod: test
---

However a drive ends, the next one shall go on from there.

1. {#saved} The place of each item in its workflow, its result, its findings and its counts shall be saved at every step.
2. {#any-end} This shall hold for a stop by the owner, a crash, a kill and a loss of power.
3. {#files} What an author had written when it was cut short shall be kept and gone on from.
4. {#not-twice} An action with an effect outside that was cut short shall not be done again unless it is safe to, or a person says so.
5. {#outage} When the service behind an agent is down, the drive shall wait for it and not use up attempts.

## Rationale

Work of hours is only left alone overnight if nothing is lost by an accident.
