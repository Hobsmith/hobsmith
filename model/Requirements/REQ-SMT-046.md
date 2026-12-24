---
type: Requirement
id: REQ-SMT-046
name: "Hobsmith shall do what the project asks for at a time, after a merge or when something happens, beside its work items"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-036
verificationMethod: test
---

A project shall be able to declare tasks of scripts, agents and actions that belong to no work item, and when they start.

1. {#start} A task shall start by the clock, after a merge, by an event of a plugin, or when the owner says so.
2. {#once} A time that was missed shall be made up for once, and an event shall start its task once.
3. {#work} What a task finds shall be able to become a work item, and the same finding shall not become two.
4. {#beside} A task that needs no agent shall not hold up the work items.

## Rationale

Health checks, publications and answers to messages are part of keeping a product, and are no step of any one item.
