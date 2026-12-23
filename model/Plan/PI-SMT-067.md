---
type: PlanningItem
id: PI-SMT-067
name: "Outages: a dead model server or a provider's rate limit is waited out, not counted as an attempt (ADR-SMT-031)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 019971e before the history was made public
---

Build ADR-SMT-031 once it is accepted:

1. `src/health.rs`: the probe of an endpoint, and the reading of a Claude log for a rejected rate
   limit and its reset time.
2. One place that runs an agent for all four call sites of the drive (plan, node, review, split),
   which checks a failed run, records `infra_error`, waits and runs again.
3. The `outage` and `outage_end` events; `sysmith watch` shows the wait.
4. `[drive] outage_wait`, checked by `sysmith check`.
5. Tests with a closed port and a log with a rejected limit; a run on the demo with its server
   stopped and started again.
