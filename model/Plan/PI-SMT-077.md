---
type: PlanningItem
id: PI-SMT-077
name: "An item loses neither tries to the clock nor work to a new text"
status: done
itemType: task
parent: PI-SMT-036
questions:
  - id: Q1
    text: 'ADR-SMT-034 §4 says that a session which ran out of time counts as a visit. On 22 December 2026 this used up a try of PI-EX-523, whose reviews went from two blocking findings to one and one. May the ADR be amended: such a session does not count towards the limit of visits, and an item keeps its result when the workflow gives it a new text or splits it?'
    status: answered
    recommended: "Yes"
    answerBy: human
    answer: "Yes"
    answeredAt: 2026-12-22T08:30:00Z
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 00d0753 before the history was made public
---

Four faults seen with PI-EX-523 on 22 December 2026, after ADR-SMT-034:

1. A session that ran out of time and went on from its files counted towards the author's four visits. It no longer does; it
   may still happen twice in a row only.
2. When the arbiter or the split agent gave the item a new text, its result was dropped, though the text often asks for one
   more fix. The result is kept now, and the next run goes on from it.
3. A rewritten item was not run again by a drive that stays, since nothing about it changed after its run. It is now, within
   its budget.
4. An item that went on from its result worked in a copy of the branch as it was when the item began, so its author could not
   see the new text of the item in the model, nor the answers to its questions. The result is brought onto the branch as it is
   now, unless the two conflict.
