---
type: PlanningItem
id: PI-SMT-072
name: "Gap rules, a scout and priorities (ADR-SMT-035)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: be361fe9f69171e9bb9d781f3289ca69813fe017
  - commit: b5f3b782aeb45585073fb4de940863359eb56571
---

Asked for by the owner on 22 December 2026. `src/gaps.rs` (the queries, `sysmith gaps`, writing the items), the scout
as a planning round of its own (`sysmith scout`, `[kind.goal.scout]`, `templates/scout.md`), and both in the drive.
Added the same day at the owner's word: `every` for a rule, and the `priority` of a work item with `sysmith priority`
(`src/priority.rs`).
