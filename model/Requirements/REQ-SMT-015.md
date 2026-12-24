---
type: Requirement
id: REQ-SMT-015
name: "Hobsmith shall judge a result by its own run of the checks, and be able to confine them"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-007
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Confinement of checks on request, by the kernel; refused where the machine cannot do it; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-049
verificationMethod: test
---
1. {#own-run} Hobsmith shall run the checks that decide a result itself, outside the agent's sandbox. What an agent reports about them shall not count.
2. {#confined} A project shall be able to have its checks run confined: to their own workspace, to the folders and ports it names, without the user's other files and without Hobsmith's own data.
3. {#refuse} If confinement is asked for and the machine cannot do it, Hobsmith shall not run the check.
4. {#said-plainly} Where checks run unconfined, the documentation shall say what that means.

## Rationale

Checks execute code the agent wrote, so they need containment too (ADR-SMT-007).

Builds need folders and tools that only the project knows, so confinement is asked for and not the default (the owner, 24 December 2026). The kernel confines, as it does for plugins (ADR-SMT-049).
