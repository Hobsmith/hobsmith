---
type: PlanningItem
id: PI-SMT-024
name: "The top-level repository: layout, sysmith init, manifest and check commands"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-002
  - PI-SMT-026
questions:
  - id: Q1
    text: By default, does a new product keep its code in the top-level repository, or in separate component repositories named in the manifest?
    status: answered
    answer: sysmith init asks; the default is code in the top-level repository.
    answeredAt: 2026-12-19T10:51:10Z
  - id: Q2
    text: For a product line, are goals and work items tied to a single product (a configuration), to the line, or either?
    status: answered
    answer: 'Either: a goal or work item applies to the whole line unless it names a configuration; work on a shared feature is written once at line level. No design work until a product line is first built with Sysmith.'
    answeredAt: 2026-12-19T10:45:07Z
---

Define the layout of a product's top-level repository and its version (ADR-SMT-019), and provide
the commands that create and maintain it: `sysmith init`, adding a component repository and
changing a pinned commit, and the check command. Lay out Sysmith's own repository the same way
(REQ-SMT-040).

The first milestone supports a product whose code is in the top-level repository or in one
component repository. More than one component is PI-SMT-016.

## Decided by the owner on 19 December 2026

- `sysmith init` asks where the code lives; the default is the top-level repository.
- For a product line, a goal or work item applies to the whole line unless it names a
  configuration. No design work on this until a line is first built with Sysmith.
