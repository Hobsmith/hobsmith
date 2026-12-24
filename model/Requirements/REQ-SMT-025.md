---
type: Requirement
id: REQ-SMT-025
name: "A check shall be a command of the project, and agents and people shall judge as steps of the workflow"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-010
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Checks are commands; agents and people judge in the workflow; the project decides what may pass without a command; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
1. {#any-command} A check shall be a command that the project declares. Hobsmith shall not depend on a language or a build system.
2. {#chosen-by-change} Hobsmith shall run a check when files it is meant for have changed, and a check meant for everything every time.
3. {#agents-and-people} The workflow shall say which agents and people judge a result, and whether a result may pass without a command check.
4. {#known} The author's brief shall name the checks.
5. {#not-its-own-judge} An agent shall not change the checks that judge its work. A new check written by an agent shall count only after it has been proved and merged.

## Rationale

Never assume a particular programming language or build system; a product is made of components,
each checked in its own way. The owner wants agents to do checking: as reviewers beside commands,
and by writing the checks that Hobsmith then runs (ADR-SMT-010).

Agents and people stand in the workflow, where their verdicts lead somewhere; declared as checks they had no effect (approved by the owner, 24 December 2026).
