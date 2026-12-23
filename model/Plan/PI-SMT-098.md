---
type: PlanningItem
id: PI-SMT-098
name: "Pi as an agent"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "An item goes through its whole workflow with the real Pi, with a scripted model"
  - id: A2
    text: "A full session hands over, and a session is gone on with, as with OpenCode"
  - id: A3
    text: "An error of the model's service is seen although Pi ends well, and an unknown model fails at once"
  - id: A4
    text: "The same with a real local model"
questions:
  - id: Q1
    text: "Shall there be an adapter for Pi, and when may it use the graphics cards?"
    status: answered
    answerBy: human
    answer: "yes lets build the pi adaptor as well. build the code first, we'll use the GPU only once the design is done"
    answeredAt: 2026-12-23T09:00:00Z
---

Asked for by the owner on 23 December 2026: Hobsmith is the outer loop and replaces no agent that is good at what it does. A1 to A3 were tried with version 1.4.0 of Pi and a scripted model server. A4 waits until the design of the public pages is done.
