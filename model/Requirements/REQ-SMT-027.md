---
type: Requirement
id: REQ-SMT-027
name: "An interrupted item shall go on where it was"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-012
amendments:
  - date: 2026-12-24
    by: claude
    reason: "The place of an item is saved after every step, in place of being derived from verdicts; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-034
verificationMethod: test
---
1. {#save} Hobsmith shall save after every step where an item stands: its step, its result, the findings and the counts.
2. {#go-on} After an interruption the item shall go on at the step it stopped at, with the files that were already written, as long as they are within what it may change.
3. {#start-over} If it is cut short again and again at the same step, it shall start its workflow over and keep its result.
4. {#still-valid} A result shall be published only if the checks passed for exactly that result. If the item's text changes, its author shall take it up again.
5. {#model-leads} What is to be done and what is finished shall be stated in the model alone. The saved state shall serve only to go on.

## Rationale

Derived state cannot drift from a model that people also edit, and makes a restart the same as a
normal step (ADR-SMT-012).

A workflow has loops, limits and several authors: verdicts alone do not say that a result is in its third round, nor what was found in the first. So the place is saved, and serves for nothing but to go on (ADR-SMT-034).
