---
type: PlanningItem
id: PI-SMT-106
name: "Short jobs go before the next step of an item"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A task that waits for an agent lets one running item make way after its current step, and that item goes on from there afterwards"
evidence:
  - commit: 551b87f65208
    criterion: A1
  - path: repo:tests/drive.rs
    criterion: A1
---

From the press office in the night to 24 December 2026: the publisher, whom a person waited for, stood behind a writer for up to half an hour.
