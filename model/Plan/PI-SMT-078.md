---
type: PlanningItem
id: PI-SMT-078
name: "Test the reviewer with planted faults"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 05e5871 before the history was made public
---

From the research of 22 December 2026, approved by the owner for the backlog.

Nobody knows how many faults the reviewer lets through. In a study of judges of agents' work, one of the author's own family
accepted 47% of wrong results and one of another family 43% (arXiv 2612.10099).

Take results that were merged, plant a small fault that the checks do not notice, and let the reviewer judge them as it judges
any result; let it judge some unchanged ones as well. Count what it catches and what it wrongly refuses, with and without the
author's own words. To run at night as a task. The copy it judges must not hold the right version.

Built as ADR-SMT-041.
