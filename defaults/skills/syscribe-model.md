---
name: syscribe-model
description: How to read the Syscribe model and cite its elements
for:
  kinds: [goal, model-work]
---

## Use when

You need the design: decisions, architecture, requirements.

## Steps

- Start with `syscribe -m <model directory> context <item id>`; it lists what the item points to.
- Read an element with `syscribe -m <model directory> show <id>`; search with `syscribe -m <model directory> search <words>`.
- Cite an element by its id (`ADR-XX-001`, `REQ-XX-010`), never by its file path.
- A decision is binding only when its status is `accepted`. A `proposed` one is a suggestion.
- When the model and a skill disagree, the model wins. Say so in your notes.

## Check before finishing

- Every id you cite exists (`syscribe -m <model directory> show <id>`).
- `syscribe -m <model directory> validate` reports no new error.

## Lessons
