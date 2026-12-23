---
type: PlanningItem
id: PI-SMT-029
name: "Slice 1: model client and journal, minimum form"
status: done
itemType: task
parent: PI-SMT-026
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # ad7d269 before the history was made public
---

Run a Syscribe MCP server for the model and read through it: the next item, an item's briefing,
its questions. Write through it: create work items as one change, add a question. Claim and
release through the command-line tool (ADR-SMT-001). A SQLite journal holding attempts, verdicts
and usage as the agent reports it, with unreported figures recorded as unknown (ADR-SMT-002,
ADR-SMT-018). `sysmith next` reports what can start and why the rest cannot.

Found while building it (Syscribe 0.66.0): `apply_changes` is all-or-nothing when an operation
fails, but it writes a batch that leaves the model invalid (for example a work item whose parent
does not exist). Sysmith therefore always dry-runs a batch first and refuses it if the validation
delta shows any new error (`ModelClient::apply_checked`). The MCP server answers out of order;
the client matches replies by request id.
