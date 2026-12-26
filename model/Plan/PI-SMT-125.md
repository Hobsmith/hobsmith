---
type: PlanningItem
id: PI-SMT-125
name: "A result that its workflow holds for the owner is not merged by the next pass of the drive"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "A result whose review passed and whose workflow ends in `hobsmith:hold` stays on its branch on every pass of the drive, until a person accepts it"
  - id: A2
    text: "A merge that the workflow asked for and that did not go through is still tried again"
evidence:
  - path: repo:tests/drive.rs
    criterion: [A1, A2]
---

ADR-SMT-033 tries a merge again that did not go through, for the results "the workflow would have merged". The code looked at the
review only. So a result that passed its review and that its workflow left to the owner (`hobsmith:hold`) was merged by the next pass of
the drive, without the owner. In the first product a check that all work has to pass went in this way on 26 December 2026. The default
workflow of older settings and the kind `known-mistake` end in `hold`, so they were open to it too.

## Done

26 December 2026. The commit of record says `Hobsmith-Merge: asked` when the workflow gave it to `hobsmith:merge`, and only such a commit
is tried again. A result held by an earlier version has no such line: it waits for `hobsmith accept`.
