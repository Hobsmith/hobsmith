---
type: PlanningItem
id: PI-SMT-075
name: "Tasks and schedules (ADR-SMT-036)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 0e003e8 before the history was made public
---

Asked for by the owner on 22 December 2026: scheduled tasks that are scripts or agents, whose answers call other tasks and
agents. `src/task.rs`, `src/schedule.rs`, `sysmith task`, `sysmith schedule`, `[task]` and `[schedule]` in `kinds.toml`,
and `templates/task.md`.
