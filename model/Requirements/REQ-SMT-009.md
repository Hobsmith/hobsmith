---
type: Requirement
id: REQ-SMT-009
name: "On success, Hobsmith shall keep the result as one commit, hold or merge it as the workflow says, and print a summary"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-003
amendments:
  - date: 2026-12-24
    by: claude
    reason: "The workflow holds or merges; what follows a failed merge; usage for cost; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
When a work item has passed its workflow, Hobsmith shall keep the result as one commit of record,
naming the item, the checks and any review.

1. {#hold-or-merge} The workflow shall decide whether the commit is held on a named branch for a person, or merged into the product's branch.
2. {#never-unchecked} Hobsmith shall publish or merge no result that has not passed the checks its workflow names.
3. {#merge-fails} A result that cannot be merged shall go back to its author, within a limit, or be held for a person. It shall not be lost.
4. {#no-push} Hobsmith itself shall push to no remote repository. Only an action that the project has set up may do so.
5. {#summary} `hobsmith run` shall print the outcome, the branch if there is one, the base and resulting commits, each check with its verdict, the number of attempts, and the usage, saying so where it is unknown.

## Rationale

The first milestone ends at a branch a person can review (ADR-SMT-003). Merging comes with the later
merge queue.

A project may let its workflow merge (ADR-SMT-028); then what has not passed must be kept out by Hobsmith, and what cannot be merged must not be lost.
