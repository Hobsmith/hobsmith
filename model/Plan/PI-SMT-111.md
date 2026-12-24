---
type: PlanningItem
id: PI-SMT-111
name: "One skill, two readers"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "The author of a step gets Steps, a judge gets Judge by, both from one file, and both get what is under neither"
  - id: A2
    text: "`for` can say who writes with a skill and who judges by it; a skill without that is given as before"
  - id: A3
    text: "The skills of the press office use it, and its writer gets the rules by which its editor judges"
evidence:
  - ref: TC-SMT-156
    criterion: [A1, A2]
  - path: repo:notes/one-skill-two-readers.md
    criterion: A3
---

The second of ADR-SMT-052.

## Done

24 December 2026: `Skill::read_by` in `src/skills.rs`, with `an_author_and_a_judge_read_one_skill_each_for_their_task`; described in `defaults/guide/skills.md`. In the press office the faults for which the chief editor
sends a page back stand in the skill `page-copy`, for the writer too.
