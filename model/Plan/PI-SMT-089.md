---
type: PlanningItem
id: PI-SMT-089
name: "Reviewers hand over too, and lose no finding"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A review that grows past the limit goes on in a fresh session of the same attempt"
  - id: A2
    text: "A finding that was written down is in the verdict, unless the reviewer withdrew it, after a handover and after a session that broke off"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 25fde30 before the history was made public
  - path: repo:tests/drive.rs
    criterion: [A1, A2]
questions:
  - id: Q1
    text: "ADR-SMT-044 leaves reviewers out of handovers. Shall they hand over as well, with each finding written to a file as soon as it is made?"
    status: answered
    answerBy: human
    answer: "Yes"
    answeredAt: 2026-12-22T13:15:00Z
---

A review of PI-EX-528 went past 200,000 tokens, and the one before it broke off and took its findings with it.
