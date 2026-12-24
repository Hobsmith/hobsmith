---
type: PlanningItem
id: PI-SMT-105
name: "One more thing: a note to an item that is worked on"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "`hobsmith note` and the page add a note to an item; when it is under way, its author goes on from the result with it after the current step, without a restart of the drive"
  - id: A2
    text: "The reviewers judge by the note as well"
  - id: A3
    text: "An edit of the item's file counts in the same way once it is committed"
  - id: A4
    text: "`hobsmith check` names an item that asks to write what its kind may not, and a merge that is held says which files are in the way"
evidence:
  - commit: b8986fdba49f
    criterion: [A1, A2, A3, A4]
  - path: repo:tests/drive.rs
    criterion: [A1, A2, A3]
---

From driving the press office in the night to 24 December 2026: ten restarts of the drive only to tell a running item something, an attempt refused because its item asked for a path that its kind may not write, and a passed result held without a word on which file was in its way. The owner agreed ("Yes") on 24 December 2026.
