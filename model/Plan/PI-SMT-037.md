---
type: PlanningItem
id: PI-SMT-037
name: "Escalation ladder: a stronger profile after repeated failures"
status: todo
itemType: task
parent: PI-SMT-036
---

A profile names a fallback, such as `opencode-qwen` then `claude-sonnet` then the owner. After N refused attempts or break-offs on an item, the next attempt goes to the fallback, within the item's budget (ADR-SMT-023).

**Evidence.** PI-EX-009 took six Qwen attempts over about an hour; PI-EX-011 three, without passing.

Needs an ADR (amends ADR-SMT-011).
