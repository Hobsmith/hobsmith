---
type: PlanningItem
id: PI-SMT-080
name: "A limit on a session's context, with a handover to a fresh session"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 042c395 before the history was made public
---

From the research of 22 December 2026, approved by the owner for the backlog.

A profile's `context_budget` (120,000 tokens on the first product) is not enforced. In the logs of 22 December 2026 the local model wrote
97 tokens a second below 50,000 tokens of context and about 50 above 200,000, tools included, and three quarters of the agents'
time went by above 100,000. Takes in PI-SMT-054.

Near the budget, ask the session for a short handover (what is done, what was found out, what is next), and go on from the files
and that note in a new session of the same attempt. Measure whether the time saved is worth what is forgotten.

Built as ADR-SMT-044. The measuring is PI-SMT-087.
