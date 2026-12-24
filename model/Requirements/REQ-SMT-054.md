---
type: Requirement
id: REQ-SMT-054
name: "A person shall be told what is missing before the first run, in words that say what to do"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-032
verificationMethod: test
---

Setting a project up shall need this manual and no other help.

1. {#check} One command shall name everything that would make a run fail on this machine: settings, agents, tools and the sandbox.
2. {#never} It shall name an item that asks to write what its kind may not.
3. {#overwrite} Setting up shall never overwrite a file.
4. {#apart} Two products of the same name shall not share their state unseen.
5. {#manual} The manual shall be part of the program, readable by a person and by a language model.

## Rationale

Of what stood in the way of a stranger on 23 December 2026, most was found only when the first run failed.
