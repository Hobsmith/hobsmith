---
type: PlanningItem
id: PI-SMT-091
name: "The page draws the bigger picture: all work items, and what waits for what"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "Each part of the product that the configuration names is shown with its requirements, code and tests as the model has them"
  - id: A2
    text: "Every open item is shown after those it waits for, with a line between them"
  - id: A3
    text: "The loop around the items is drawn, with the step it is at and what else brings new work"
  - id: A4
    text: "A technical view shows the agents, the flow, the decision points and the retries"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 8a827f0 before the history was made public
    criterion: A1
    rationale: "Built and taken out again: the owner wants to configure nothing and to see planning items only (Q2)."
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 23d0e2d before the history was made public
  - path: repo:src/road.rs
    criterion: A2
  - path: repo:src/outer.rs
    criterion: A3
  - path: repo:src/flow.rs
    criterion: A4
questions:
  - id: Q1
    text: "Shall the page also draw all work items and what waits for what, on the way to the first version?"
    status: answered
    answerBy: human
    answer: "Draw the bigger picture"
    answeredAt: 2026-12-22T14:20:00Z
  - id: Q2
    text: "The progress of each part needs a table in project.toml. Keep it, or show planning items only?"
    status: answered
    answerBy: human
    answer: "Hmm the road has to be configured.. what if we only show the planning items"
    answeredAt: 2026-12-22T14:35:00Z
  - id: Q3
    text: "Shall the page also draw the outer loop: plan, do the items, merge, test, plan again?"
    status: answered
    answerBy: human
    answer: "Yes!"
    answeredAt: 2026-12-22T14:45:00Z
  - id: Q4
    text: "How technical shall the page be?"
    status: answered
    answerBy: human
    answer: "I want a more techno view showing the agents the flow and the decision points and retries."
    answeredAt: 2026-12-22T14:45:00Z
---

Asked for by the owner on 22 December 2026.
