---
type: Requirement
id: REQ-SMT-017
name: "A change that no check looks at shall not pass unnoticed"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-010
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Files that no check looked at are named, or sent back on request; faults are planted in place of line coverage; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-043
verificationMethod: test
---
1. {#name-it} When a result changes files that none of its checks looked at, Hobsmith shall name these files to the reviewer and in the commit.
2. {#strict} A project shall be able to have such a result sent back instead. Its author can then give a reason, and the reviewer judges it.
3. {#tests-notice} A workflow shall be able to plant faults in the changed code and send the result back if the tests don't notice them.
4. {#coverage} Line coverage shall be a matter for the project's own checks.

## Rationale

Code that no check covers is a failure, not a pass. Scoping it to the change keeps it practical and
language-neutral (ADR-SMT-010).

A check is any command: it may read a text, a drawing's file or a model as well as run a test. Not all work has one: where a kind of work names no command, its judges look at the whole result, and there is nothing to report (asked by the owner on 24 December 2026: "we may not only use this for coding").
