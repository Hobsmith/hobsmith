---
type: PlanningItem
id: PI-SMT-035
name: "Slice 1: drive Claude Code for architecture work"
status: done
itemType: task
parent: PI-SMT-026
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # b8e9e0c before the history was made public
---

The owner's direction of 19 December 2026: architecture work on the first product is done by Claude,
through Sysmith; development and tests by OpenCode on the local model.

So slice 1 drives two ecosystems: a Claude Code adapter (`claude -p` with JSON output, the
owner's subscription sign-in, its own sandbox required) for the planning step and the model-work
kind, beside the OpenCode adapter (PI-SMT-030) for the coding kind. Both behind the adapter
interface of PI-SMT-030.
