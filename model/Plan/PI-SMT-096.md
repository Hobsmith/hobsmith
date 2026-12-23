---
type: PlanningItem
id: PI-SMT-096
name: "Call it Hobsmith"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "The code, the defaults, the manual and the living parts of the model say Hobsmith"
  - id: A2
    text: "Results merged under the old name still count"
  - id: A3
    text: "The first product runs with the new name and keeps its journal, its branches and its unfinished work"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 5cf402c before the history was made public
  - path: repo:src/formerly.rs
    criterion: A2
  - path: repo:README.md
    criterion: A1
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 5cf402c before the history was made public
    criterion: A3
    rationale: "The first product was brought over on 23 December 2026, after a rehearsal on a copy: configuration valid, 73 branches and kept results, journal and both unfinished items there."
questions:
  - id: Q1
    text: "Which name shall it have?"
    status: answered
    answerBy: human
    answer: "i want hobsmith"
    answeredAt: 2026-12-23T04:16:00Z
  - id: Q2
    text: "Shall a command bring over products made under the old name?"
    status: answered
    answerBy: human
    answer: "we don't need a command for that!"
    answeredAt: 2026-12-23T04:35:00Z
---

Asked for by the owner on 23 December 2026. Built as ADR-SMT-050.
