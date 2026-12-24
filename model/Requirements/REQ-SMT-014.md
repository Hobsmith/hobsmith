---
type: Requirement
id: REQ-SMT-014
name: "Hobsmith shall make the commit of record itself, run nothing that the agent left in git, and have the checks pass on a clean copy of it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-009
amendments:
  - date: 2026-12-24
    by: claude
    reason: "No clean copy where all work is done in one tree; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-053
  - date: 2026-12-24
    by: claude
    reason: "The commit is made in the agent's workspace with git's settings put back; the checks run once more on a clean copy; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-009
verificationMethod: test
---
1. {#own-commit} Hobsmith shall make the commit of record itself, from the final content of the agent's workspace. The agent's own commits shall not become part of it.
2. {#origin} The commit shall name the item, the attempt, the agent profile, the model, the version of the brief's template, the checks and the review.
3. {#nothing-runs} Hobsmith's git shall execute no hook, filter or setting that the agent left behind.
4. {#checked-clean} Before a result is published or merged, its checks shall have passed on a clean copy of exactly that commit. Where a project has all work done in one tree, there is no such copy, and the manual shall say so.

## Rationale

Agents may checkpoint; the commit that is judged must be exactly what Hobsmith built from inspected
content (ADR-SMT-009).

What git ignores, such as the output of an old build, stays in the agent's folder, and a check may pass for that alone. So the checks run once more on a clean copy before the result counts (the owner, 24 December 2026).
