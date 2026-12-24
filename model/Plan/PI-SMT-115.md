---
type: PlanningItem
id: PI-SMT-115
name: "What a skill is worth"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "`hobsmith skills` shows for each skill and lesson how often it was given and how often what was made with it was done again, and which skills were never given"
  - id: A2
    text: "It names no cause, and says so where there are too few cases"
evidence:
  - ref: TC-SMT-158
    criterion: [A1, A2]
---

The sixth step of ADR-SMT-052.

## Done

24 December 2026, with `a_skill_brings_its_check_and_is_counted` in `tests/drive.rs`; described in `defaults/guide/skills.md`.
