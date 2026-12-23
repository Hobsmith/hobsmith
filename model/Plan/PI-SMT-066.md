---
type: PlanningItem
id: PI-SMT-066
name: "Watch mode: an event stream, snapshots and sysmith watch for visualisations (ADR-SMT-030)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 67635a0 before the history was made public
---

Build ADR-SMT-030 once it is accepted, in steps:

1. `events.jsonl` written by `drive` and `run`: drive, item, node, limit, attempt, check, review,
   waiting and alarm events.
2. `agent` events from the agents' logs, for OpenCode and Claude Code.
3. `sysmith watch --json` with the snapshot, `--from` and `--item`; `sysmith graph --json` as the
   graph of the snapshot.
4. `sysmith watch --serve`: snapshot, server-sent events, graph and history; read only, on
   127.0.0.1 by default.
5. `sysmith watch` as a text view, and `sysmith log <item>` and `sysmith history <item>` on the
   same events.
6. An example page that draws the graph with the current node, a timeline of attempts and the
   tokens and cost, kept out of Sysmith's binary.

Done on 20 December 2026, steps 1 to 6; see ADR-SMT-030, "Built".
