---
type: PlanningItem
id: PI-SMT-116
name: "Nothing to change can be the right answer"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "An item for the open findings of a passed review is done when its author changes nothing and answers every finding; the answers stand in its evidence"
  - id: A2
    text: "Without an answer to every finding it stops as it did before"
  - id: A3
    text: "It needs no new setting"
evidence:
  - ref: TC-SMT-030
    criterion: [A1, A2]
  - path: repo:defaults/guide/workflows.md
    criterion: A3
---

Hobsmith writes an item for the open findings of a review: "Close each one, or say in the result why it should stay as it is." Whoever does the second changes no file. The result is then `nothing`, the run ends, the item stays
`todo` and is not started again, and the goal above it waits without a word. Seen twice on 24 December 2026 in the project of the public site (PI-HS-032 and PI-HS-036 there): in both, the author was right and had written why.
A person had to add the evidence and close them.

## Done

24 December 2026. No review looks at it once more: the review that left these findings had passed with them. A finding that must not stay is `blocking`, and such a result does not pass.
