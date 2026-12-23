---
type: PartDef
name: UsageLedger
domain: software
satisfies:
  - REQ-SMT-039
---

Keeps track of what Hobsmith uses (ADR-SMT-018).

- Counts each attempt and planning round from what the Journal recorded, in every unit reported,
  preferring a gateway's figure and keeping "unknown" as unknown.
- Reports usage against results for a goal and for a period, split by ecosystem, model and task
  kind, alongside the context measurements.

It limits nothing. Budget limits are left open; if they are introduced, this is what they would
be counted from.
