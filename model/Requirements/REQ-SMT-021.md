---
type: Requirement
id: REQ-SMT-021
name: "Every item shall be worked on in a place of its own, which the project chooses and Hobsmith clears away"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-009
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Clones, worktrees or one tree, as the project chooses; cleared away; one repository; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-053
verificationMethod: test
---
1. {#own-place} Hobsmith shall do the work in a place of its own, made from a recorded commit, and never in the owner's checkout.
2. {#choice} A project shall be able to choose between a clone for each item, a worktree for each item, and one tree for all items one after the other. Without a choice it shall be a clone.
3. {#nothing-else} Hobsmith shall take over only what is in that place, and only files that the kind of work allows.
4. {#same-for-judges} A judge shall see exactly the commit it judges, whatever the choice. In one tree, author and judge shall be told that files which git ignores may be from earlier work.
5. {#cleared-away} When an item is finished, its place shall be removed. Until then it shall be kept.
6. {#references} A project shall be able to name folders outside that its agents may read. Under Hobsmith's sandbox they cannot change them.
7. {#one-repository} A project shall be one repository.

## Rationale

A workspace is a set of pinned repositories; the first version supports a set of one (ADR-SMT-009).

The owner on 24 December 2026: "i think we need to support all possibilities". A project is one repository; whoever needs several has git's submodules.
