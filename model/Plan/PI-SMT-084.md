---
type: PlanningItem
id: PI-SMT-084
name: "The page shows what the agents say and do"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A running item can be watched on the page, and new entries appear by themselves"
  - id: A2
    text: "A finished item shows the same, each session apart"
  - id: A3
    text: "It needs the token, and shows what agents wrote as text only"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # be3d0fe before the history was made public
  - path: repo:defaults/web/app.js
    criterion: [A1, A2]
  - path: repo:tests/drive.rs
    criterion: A3
questions:
  - id: Q1
    text: "Shall the page also show, to read only, what the agents say and do on an item?"
    status: answered
    answerBy: human
    answer: "Yes do that"
    answeredAt: 2026-12-22T11:35:00Z
---

Until now the page showed an agent's latest action only, and the rest was for `sysmith log` in a terminal. The stream kept 200 characters
of an agent's message; it keeps the whole of it now, up to 8,000.
