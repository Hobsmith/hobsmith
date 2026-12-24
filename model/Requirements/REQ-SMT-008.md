---
type: Requirement
id: REQ-SMT-008
name: "Task kinds, pipeline steps and roles shall be defined by the project, not by Hobsmith's code"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-004
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Brought to what is built: a workflow in place of a pipeline, default role names, priorities; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
Hobsmith shall take the definition of every kind of work from the project's configuration: the paths
an agent may and may not change, the steps with their roles and profiles, the checks, and the step to
which each verdict leads.

1. {#no-built-in} Hobsmith's code shall contain no kind of work and require no particular role. Where a project names no role, Hobsmith may use a default name.
2. {#undefined-kind} Hobsmith shall refuse a work item whose kind is not defined, and name that kind.
3. {#order-from-model} Hobsmith shall take the order of work from the dependencies and priorities in the model, not from a built-in sequence.

## Rationale

The owner does not want requirements, design or any other step hard-coded (ADR-SMT-004). Projects
differ in what they produce and in what order.
