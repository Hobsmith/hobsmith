---
type: PlanningItem
id: PI-SMT-085
name: "Mistakes that come back become checks"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A mistake found in two results leads to a work item for a script, without a person"
  - id: A2
    text: "A script that does not find the mistake, or finds it where it was mended, is refused"
  - id: A3
    text: "A later result with the mistake is sent back before a review"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # ff1e029 before the history was made public
  - path: repo:tests/drive.rs
    criterion: [A1, A2, A3]
---

The first of the three that the owner chose on 22 December 2026. Built as ADR-SMT-042. It takes the part of PI-SMT-044 that a script can do.
