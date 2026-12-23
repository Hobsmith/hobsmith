---
type: PlanningItem
id: PI-SMT-059
name: "Send a passed result back with review notes"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 7843c0d before the history was made public
---

A reviewer who finds a defect in a passed result can today only merge it and add a fix item, or
throw the branch away and run the item from the start. Add a third way: the owner's review notes
send the result back, and the next attempt starts from the review branch with the notes in its
digest, within the item's budget (ADR-SMT-023).

**Evidence.** The owner's review of PI-EX-011 found a wrong arbitration rule and a frame one bit
short, with a test that expected the wrong order; the result was merged and PI-EX-017 added to fix
it.

Needs an ADR (amends ADR-SMT-010 and ADR-SMT-011).

Built with ADR-SMT-034 as `sysmith send-back`.
