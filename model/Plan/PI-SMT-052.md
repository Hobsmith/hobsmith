---
type: PlanningItem
id: PI-SMT-052
name: "Same read-only Syscribe server for OpenCode"
status: todo
itemType: task
parent: PI-SMT-036
---

Pass OpenCode the read-only Syscribe MCP server through a configuration given per run, as Claude gets, so both agents read the model the same way.

**Evidence.** Claude reads through MCP, Qwen through the command line (`context` and `validate`), and the unconfined OpenCode could point the command line at the real checkout.

Amends ADR-SMT-013.
