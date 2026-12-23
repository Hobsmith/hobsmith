---
type: PlanningItem
id: PI-SMT-061
name: "A kind's fix-up commands run before its checks"
status: todo
itemType: task
parent: PI-SMT-036
---

Some failures are mechanical and the same every time, and an attempt spent on them is wasted. Let
a kind declare `fixups`: commands of `components.toml` that Sysmith runs on the workspace after
the agent finishes and before the checks, such as a formatter or adding the final newline to
changed text files. Their changes become part of the result, are listed in the commit of record,
and are judged by the scope check like the agent's own changes.

**Evidence.** Qwen writes files without a final newline. Clang refuses them, so the stack check
fails. Despite a line in the brief, this cost attempts on PI-EX-010, PI-EX-014 and PI-EX-045
(attempt 8, four files).
