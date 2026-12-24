---
type: PlanningItem
id: PI-SMT-113
name: "What the project says of itself, in templates and skills"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "`{{facts.name}}` is filled from `[facts]` in project.toml, in skills as well as in templates and parts"
  - id: A2
    text: "An unknown name is an error of `hobsmith check`, and no other placeholder is filled in in a skill"
evidence:
  - ref: TC-SMT-157
    criterion: [A1, A2]
---

The fourth step of ADR-SMT-052 (its number 3).

## Done

24 December 2026: `brief::assemble` and `Config::text_of`; described in `defaults/guide/content.md`.
