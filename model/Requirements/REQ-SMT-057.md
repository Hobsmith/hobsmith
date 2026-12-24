---
type: Requirement
id: REQ-SMT-057
name: "Hobsmith shall take changed settings while it runs, without a restart and without losing work"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-034
verificationMethod: test
---

The owner shall be able to change the workflow, the profiles and the checks of a project while a drive runs.

1. {#taken} A running item shall go on with the changed settings after the step that is under way.
2. {#kept} The change shall cost no finished step.
3. {#mistake} Settings with a mistake shall not be used; Hobsmith shall say what is wrong and go on with those from before.
4. {#session} A step shall not go on with the session of another agent or model than its profile names now.

## Rationale

Until then a drive took a change only when nothing was running. With items one after the other that could take hours, and the way out was to stop and start it.
