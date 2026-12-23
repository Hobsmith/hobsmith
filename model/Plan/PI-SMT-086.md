---
type: PlanningItem
id: PI-SMT-086
name: "Test the tests of a result with planted faults"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "An author hears once of planted faults that its tests miss"
  - id: A2
    text: "The reviewer sees the faults that no test notices"
  - id: A3
    text: "A fault that makes a loop endless does not hold up a run or a trial"
evidence:
  - commit: 0eff673a1e40a709838f2796044d110864574bc4
  - path: repo:tests/drive.rs
    criterion: [A1, A2]
  - path: repo:src/plant.rs
    criterion: A3
---

The second to be built of the three that the owner chose on 22 December 2026. Built as ADR-SMT-043; it is what PI-SMT-041 asked for.
