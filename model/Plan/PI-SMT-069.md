---
type: PlanningItem
id: PI-SMT-069
name: "A held merge is tried again on each drive pass (ADR-SMT-033)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 5e265b9 before the history was made public
---

Build ADR-SMT-033 once it is accepted:

1. `retry_held_merges` in `src/drive.rs`: for each `sysmith/<item>` branch that is not merged, whose
   item is not done, and whose commit of record says `Sysmith-Review: pass` or `arbitrated`, run the
   land action's merge; accept the item's ADRs when the owner does not reserve `adr.accept`.
2. Call it in the drive loop before `record_merged`, inside the checkout.
3. A `merge_retry` event, once per branch and commit, for a failed retry.
4. Tests: a held branch whose conflict is gone is merged and its item done; a disputed result is not
   merged; a failed retry leaves the branch and reports once.
