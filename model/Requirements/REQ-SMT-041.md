---
type: Requirement
id: REQ-SMT-041
name: "Hobsmith shall be usable by programs and extended by ordinary commands"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-020
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Ordinary commands in place of script points with an interface of their own; a time limit for each; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
1. {#without-a-person} Every command shall run to its end without input, unless it asks for a consent that can be given in advance.
2. {#json} Every command that reports something shall be able to give it as JSON in a versioned form. The manual is a text.
3. {#exit-codes} They shall tell apart success, a failed result, waiting for a person, and an error of Hobsmith itself.
4. {#ordinary-commands} A project shall be able to add its own commands as checks, workflow steps, start conditions, search rules, tasks and alarms, without changing Hobsmith.
5. {#no-yes} A command that fails, takes too long or answers unreadably shall not count as consent.
6. {#no-special-power} No command shall replace a check that has not passed, or a decision that is kept for a person.
7. {#not-by-the-agent} An agent shall not change commands that decide about its own work.

## Rationale

The owner wants Hobsmith scriptable wherever it makes sense. Declarations cover the common cases;
scripts cover the rest, at fixed points and with recorded answers, so that the loop stays
deterministic and explainable (ADR-SMT-020).
