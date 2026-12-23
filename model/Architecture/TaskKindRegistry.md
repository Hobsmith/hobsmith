---
type: PartDef
name: TaskKindRegistry
domain: software
satisfies:
  - REQ-SMT-008
  - REQ-SMT-018
---

Loads the project's definitions of task kinds, pipelines, roles, agent profiles and gate
policies (ADR-SMT-004, ADR-SMT-006), and answers the Orchestrator's questions about them.

- Refuses a work item whose kind is not defined.
- Refuses a pipeline whose verifying step is not independent of its authoring step.
- Holds no built-in definitions. Example definitions ship as files, not as code.
