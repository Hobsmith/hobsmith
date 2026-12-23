---
type: PlanningItem
id: PI-SMT-083
name: "Priorities and acceptance criteria are Syscribe's own"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "Sysmith reads and writes priorities in Syscribe's field, and takes the effective priority from its `next`"
  - id: A2
    text: "Sysmith writes criteria into Syscribe's field, and a done item has every criterion met or waived"
  - id: A3
    text: "The workflow can give an item a new text although agents may not reword a criterion"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # aa56b19 before the history was made public
  - path: repo:src/priority.rs
    criterion: A1
  - path: repo:src/acceptance.rs
    criterion: A2
  - path: repo:tests/drive.rs
    criterion: [A1, A2, A3]
questions:
  - id: Q1
    text: "Syscribe now has priorities (issue 622) and acceptance criteria (issue 624) of its own. May ADR-SMT-035 and ADR-SMT-038, which you accepted, be amended so that Sysmith uses those and gives up its own?"
    status: answered
    recommended: "Yes"
    answerBy: human
    answer: "Yes do it"
    answeredAt: 2026-12-22T10:15:00Z
---

Sysmith asked for both and kept its own until then: the priority as a tagged value of `Sysmith::WorkItem`, and the criteria as a
list in the item's text. With two places for one thing, `syscribe next` and `sysmith next` could disagree.

Syscribe is stricter in two ways: a done item needs every criterion met or waived, and an agent may not reword or remove one.
