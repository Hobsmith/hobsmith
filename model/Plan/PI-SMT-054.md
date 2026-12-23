---
type: PlanningItem
id: PI-SMT-054
name: "Enforce the context budget during an attempt"
status: todo
itemType: task
parent: PI-SMT-036
---

Use `context_budget` to set the agent's own compaction of its history, not only to size the brief.

**Evidence.** Two Qwen attempts peaked at about 126k and 138k tokens, above the profile's 120k.

Needs an ADR (amends ADR-SMT-013).
