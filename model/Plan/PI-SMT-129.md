---
type: PlanningItem
id: PI-SMT-129
name: "The planner has a turn while only small or waiting items are open"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "A goal whose open items tidy up or wait for a person is planned on, and not again before more is done"
evidence:
  - path: repo:tests/drive.rs
    criterion: A1
---

The planner of the first product had no turn for nine days.

## Done

30 December 2026 (ADR-SMT-054). The planner may also find nothing more to plan.
