---
type: PlanningItem
id: PI-SMT-116
name: "Nothing to change can be the right answer"
status: todo
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "An item for open findings whose author changes nothing, and gives a reason for each finding, goes to its review with these reasons, and is done when the review agrees"
  - id: A2
    text: "An item whose author changes nothing and gives no reason stops as it does now, and `hobsmith status` names it"
  - id: A3
    text: "It needs no new setting"
---

Hobsmith writes an item for the open findings of a review: "Close each one, or say in the result why it should stay as it is." Whoever does the second changes no file. The result is then `nothing`, the run ends, the item stays
`todo` and is not started again, and the goal above it waits without a word. Seen twice on 24 December 2026 in the project of the public site (PI-HS-032 and PI-HS-036 there): in both, the author was right and had written why.
A person had to add the evidence and close them.
