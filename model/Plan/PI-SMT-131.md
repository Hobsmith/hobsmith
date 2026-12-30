---
type: PlanningItem
id: PI-SMT-131
name: "A long run is not reported as stalled while its steps go on"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "`hobsmith status` calls a run stalled when the step it is at takes longer than the limit, and not when the whole run does"
evidence:
  - path: repo:src/lock.rs
    criterion: A1
---

The limit of ADR-SMT-023, part 3, comes from the time of one agent's attempts. A run of a workflow (ADR-SMT-028) goes through many steps, so
every long item of the first product was called stalled after 130 minutes, although its reviewer was at work.

## Done

30 December 2026. The heartbeat says since when a run is at its step, and the limit is compared with that.
