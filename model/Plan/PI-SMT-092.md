---
type: PlanningItem
id: PI-SMT-092
name: "Compare what an element says of its source with the source"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "Each item a changed element cites is laid beside it in a session that sees nothing else"
  - id: A2
    text: "A finding that quotes words the source does not have is left out"
  - id: A3
    text: "The author hears once, and the reviewer sees what is left"
  - id: A4
    text: "It finds the deviation in REQ-EX-676 of the first product that a review had passed"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 3b9ad8c before the history was made public
  - path: repo:src/sources.rs
    criterion: [A2]
  - path: repo:tests/drive.rs
    criterion: [A1, A3]
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 3b9ad8c before the history was made public
    criterion: A4
    rationale: "Run by hand on 22 December 2026 over the requirements of one module of the first product: it found the second condition of the item that REQ-EX-676 leaves out."
---

Chosen by the owner on 22 December 2026 ("1 and 2") from the research into the quality of what the local model makes. Built as ADR-SMT-046.
