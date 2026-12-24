---
type: Requirement
id: REQ-SMT-019
name: "An agent shall run only under a protection level that the project allows"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-007
amendments:
  - date: 2026-12-24
    by: claude
    reason: "The network is enforced in Hobsmith's own sandbox; limits of a kind and of files are kept; no record for now; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-007
verificationMethod: test
---
1. {#no-silent-default} Every agent profile shall name its protection level. Hobsmith shall warn when an agent runs unconfined.
2. {#confined} Under Hobsmith's sandbox an agent shall reach only its workspace, the folders it is given to read, and the network destination the level names.
3. {#cannot} If an agent cannot run under the level its profile names, Hobsmith shall refuse and say so.
4. {#limit} A project shall be able to say which levels may work on a kind of work or on certain files. Hobsmith shall run nothing that breaks this.

## Rationale

What an agent may do is the project's choice per profile, from a local model behind a gateway to an
open network with cloud models (ADR-SMT-007). The choice must be explicit, enforced and visible to
the reviewer.

Kept simple, with easy defaults (the owner, 24 December 2026: a new project begins with what is easy, and tightens what it needs): what does not fit is found when the configuration is read, and nothing runs. How an agent was confined is not recorded for now.
