---
type: PlanningItem
id: PI-SMT-073
name: "Check the merged result, not only the branch"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 57dc862 before the history was made public
---

Added by the owner on 22 December 2026, from a comparison with other tools (Gas Town runs its gates on the merged
stack before it lands).

A result is checked and reviewed on the base its item started from. When the product's branch moved meanwhile and git
merges cleanly, `sysmith:merge` merges without running anything again, and so does the retry of a held merge
(ADR-SMT-033) and `sysmith accept`. Two results that each pass can break each other: one renames a function, the other
calls it. Main is then broken, and the next item is blamed for it or finds its checks `failing_at_base`.

Wanted:

1. When the branch moved in more than Sysmith's own bookkeeping (claims, questions, statuses in the plan), make the merge
   in a workspace first and run the graph's gate checks on the merged tree.
2. When they pass, the product's branch gets exactly that tree. When they fail, the result goes back to its author on
   top of the moved branch, as a conflict does (ADR-SMT-034 §5), with the output of the checks.
3. The checks run outside the checkout's lock. If the branch moved again meanwhile, it starts over, a bounded number of times.
4. A test in `tests/drive.rs`: two results that are each right and wrong together.

To decide, in an ADR: whether the review is repeated when only the checks were, and how to treat a check that already
fails on the moved branch without the result.

Built as ADR-SMT-039, which settles both questions.
