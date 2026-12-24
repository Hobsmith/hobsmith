---
type: PlanningItem
id: PI-SMT-112
name: "Parts: write once what several templates need"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "`{{> name}}` puts `hobsmith/parts/<name>.md` into a template, a fragment or a skill; a part may hold placeholders and conditions, and no other part"
  - id: A2
    text: "A part that is missing or nests is an error of `hobsmith check`; `hobsmith init` brings the parts that its templates share"
evidence:
  - ref: TC-SMT-157
    criterion: [A1, A2]
---

The third step of ADR-SMT-052 (its number 2).

## Done

24 December 2026: `brief::assemble` and `Config::text_of`; described in `defaults/guide/content.md`.
