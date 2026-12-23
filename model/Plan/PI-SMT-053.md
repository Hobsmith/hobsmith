---
type: PlanningItem
id: PI-SMT-053
name: "Checked model writes for Claude"
status: todo
itemType: task
parent: PI-SMT-036
---

Let Claude write the model through Syscribe's `apply_changes` on its workspace's model, which refuses a batch that leaves the model invalid, instead of editing Markdown by hand and learning of an error only at the gate.

Amends ADR-SMT-013.
