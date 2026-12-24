---
type: PlanningItem
id: PI-SMT-117
name: "Changed settings are taken while a drive runs"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-057
acceptance:
  - id: A1
    text: "A workflow that is changed while an item is worked on counts from the item's next step, without a restart and without repeating a step"
  - id: A2
    text: "Settings with a mistake are named once and not used"
  - id: A3
    text: "A profile that was given another agent or model does not go on with the old session"
  - id: A4
    text: "The manual says how it works"
evidence:
  - ref: TC-SMT-159
    criterion: [A1, A2, A3]
  - path: repo:defaults/guide/operating.md
    criterion: A4
---

The owner, 24 December 2026: "would be nice to be able to update the graph on the fly and reload".

## Done

24 December 2026. The running item stops between two steps as it does for an urgent one, and its saved walk goes on with the new settings. No new command and no new setting. The page of `hobsmith web` read the settings anew before already.
