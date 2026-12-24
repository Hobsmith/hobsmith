---
type: PlanningItem
id: PI-SMT-107
name: "Two products of one name keep apart"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A product does not get the state of another that has the same name: it is told where the other is, and the state of one that is gone is put aside and not removed"
  - id: A2
    text: "A product that was moved, and a clone of it, go on as before"
evidence:
  - commit: 551b87f65208
    criterion: [A1, A2]
  - path: repo:tests/check.rs
    criterion: [A1, A2]
---

Found by the walk of a stranger (PI-SMT-101, A3): a second "Demo" went on with the attempts of the first.
