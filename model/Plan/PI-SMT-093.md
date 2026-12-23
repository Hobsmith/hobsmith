---
type: PlanningItem
id: PI-SMT-093
name: "Look for everything an item asks for before the review"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A result without a file, a name or a link that its item or its kind asks for goes back to its author before any review"
  - id: A2
    text: "A part left out with a reason reaches the reviewer with the reason"
  - id: A3
    text: "The planner is asked for what each item makes"
evidence:
  - commit: 3b9ad8c8d03010e99a6f9aeee793acdea2aa1bc8
  - path: repo:src/complete.rs
    criterion: [A1]
  - path: repo:tests/drive.rs
    criterion: [A2]
  - path: repo:defaults/templates/plan.md
    criterion: [A3]
---

Chosen by the owner on 22 December 2026 ("1 and 2") from the research into the quality of what the local model makes. Built as ADR-SMT-047.
