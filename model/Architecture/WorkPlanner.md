---
type: PartDef
name: WorkPlanner
domain: software
satisfies:
  - REQ-SMT-031
  - REQ-SMT-032
---

The planning half of the orchestration (ADR-SMT-012): from a goal the owner gave, it works out the
next steps and writes them into the model, and it says when the goal is complete.

- **Assess:** reads the goal, its written steps and the state of the model.
- **Planning step:** has the Orchestrator run a planning agent, briefed with the goal and that
  state, to propose the next steps.
- **Check:** refuses a proposal that is invalid, unlinked, of an undefined kind, cyclic or a
  duplicate.
- **Gap rules:** applies the project's rules for gaps that need no judgement.
- **Write:** adds work items through the ModelClient, each with its origin, and never twice.
- **Again:** is asked again when the written steps finish, when one is escalated, or when the goal
  changes, until nothing further is proposed.

It holds no rules of its own. What it wrote is then picked up by the Decider like any other work.
