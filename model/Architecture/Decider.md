---
type: PartDef
name: Decider
domain: software
satisfies:
  - REQ-SMT-026
  - REQ-SMT-027
  - REQ-SMT-028
  - REQ-SMT-045
---

The dispatch half of the orchestration (ADR-SMT-012); the WorkPlanner is the other half. It is
the decision function: from the model at a commit, the project's configuration and
the recorded verdicts, it computes what can happen now and why everything else cannot.

- **Which work item:** the model's ready items, filtered by kind definition, entry conditions and
  capacity.
- **Which step:** the first step of the item's pipeline whose gate has no passing verdict that
  still applies.
- **Which attempt:** by the attempt policy (ADR-SMT-011).
- **Who is waited on:** for every item not offered, a reason and whose turn it is.

It is pure: it reads its three inputs and returns actions. It starts nothing and writes nothing.
`hobsmith next` prints its output.
