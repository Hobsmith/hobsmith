---
type: Requirement
id: REQ-SMT-008
name: "Task kinds, pipeline steps and roles shall be defined by the project, not by Hobsmith's code"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-004
verificationMethod: test
---
Hobsmith shall take the definition of every task kind from the project's configuration: the paths
an agent may edit, the paths it must not, the inputs it is briefed with, the pipeline steps and
their roles, the checks, and the gate policy.

1. {#no-built-in} Hobsmith's code shall name no task kind, role or process stage.
2. {#undefined-kind} Hobsmith shall refuse a work item whose task kind has no definition, naming the missing kind.
3. {#order-from-model} Hobsmith shall take the order of work from the dependencies between work items in the model, not from a built-in sequence.

## Rationale

The owner does not want requirements, design or any other step hard-coded (ADR-SMT-004). Projects
differ in what they produce and in what order.
