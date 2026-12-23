---
type: PlanningItem
id: PI-SMT-090
name: "The page shows the flow of an item as a diagram"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A running item shows the whole way of its workflow, where it is and what is next"
  - id: A2
    text: "Ways back that were taken are shown with the reason and how often"
  - id: A3
    text: "It can be read at the width of a phone"
evidence:
  - commit: cb12712918baff1417fa2b5c69174122113073e8
  - path: repo:src/flow.rs
    criterion: [A1, A2]
  - path: repo:defaults/web/app.js
    criterion: A3
questions:
  - id: Q1
    text: "Shall the page show the flow of the agents as a flow chart, with the start, where it is and what is next?"
    status: answered
    answerBy: human
    answer: "Yes, asked for: show the entire agent flow in a diagram, like a flow chart."
    answeredAt: 2026-12-22T14:10:00Z
---

Asked for by the owner on 22 December 2026.
