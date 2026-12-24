---
type: Requirement
id: REQ-SMT-053
name: "An agent's session shall be led so that what it learned is not lost"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-044
verificationMethod: test
---

The limits of a session shall not cost the work that was done in it.

1. {#begin} An agent that has written nothing after a time shall be told to begin, in the same session.
2. {#over} A session that grows too long shall hand over to a fresh one with a note of what it found and what is left.
3. {#goes-on} An author that ran out of time shall go on from its files before anybody judges them.
4. {#findings} A reviewer that breaks off or hands over shall lose none of its findings.

## Rationale

Local models get slower and worse as their context fills, and searching again costs the longest part of an attempt.
