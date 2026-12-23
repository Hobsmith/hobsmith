---
type: PlanningItem
id: PI-SMT-028
name: "Slice 1: skeleton, minimum top-level layout and configuration for one task kind"
status: done
itemType: task
parent: PI-SMT-026
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 11e613c before the history was made public
---

The Rust crate and the `sysmith` command. Find the top-level repository from the current
directory. `sysmith init` creates the minimum layout: an empty valid model with the agent policy,
and a configuration with one task kind, one agent profile, one component and its command checks.
Load and validate that configuration. Check the versions of `syscribe` and `git` at start-up.
Reporting commands offer JSON from the start (ADR-SMT-019, ADR-SMT-020).
