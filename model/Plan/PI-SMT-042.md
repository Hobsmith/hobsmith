---
type: PlanningItem
id: PI-SMT-042
name: "Reviewer role before the owner"
status: todo
itemType: task
parent: PI-SMT-036
---

An independent agent reviews each passed result against its item and ADRs, sees only the diff and the model, and returns findings as questions; the owner reviews the result with its findings. The reviewer never judges its own work (ADR-SMT-012).

**Evidence.** The Clang failure of PI-EX-010 and PI-EX-014 and the weak bad-example tests of PI-EX-009 were found only by the owner's review.

Needs an ADR.
