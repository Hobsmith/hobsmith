---
type: PlanningItem
id: PI-SMT-114
name: "A skill brings its check"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "A skill can name a command check, which then belongs to the gate of what was made with it, on the clean copy and at the merge too"
  - id: A2
    text: "The author's brief names the check, and `hobsmith check` refuses a name that is no command check"
evidence:
  - ref: TC-SMT-158
    criterion: [A1, A2]
---

The fifth step of ADR-SMT-052.

## Done

24 December 2026, with `a_skill_brings_its_check_and_is_counted` in `tests/drive.rs`; described in `defaults/guide/skills.md`.
