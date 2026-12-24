---
type: PartDef
name: Orchestrator
domain: software
satisfies:
  - REQ-SMT-009
  - REQ-SMT-010
  - REQ-SMT-011
  - REQ-SMT-057
---

The loop (ADR-SMT-003, ADR-SMT-012). It has the WorkPlanner work out and write down what is
missing, asks the Decider what can be done now, does it, records the verdict, and starts again.
For a goal: plan, drive the written steps, plan again, until the goal is complete, waits on a
person or is handed to one. The diagram shows one step.

```mermaid
stateDiagram-v2
  [*] --> Decide
  Decide --> AgentStep: an agent step is due
  Decide --> CheckStep: a check step is due
  Decide --> WaitPerson: a person's decision is due
  Decide --> Passed: every gate has a passing verdict
  Decide --> Refused: item cannot start
  AgentStep --> Decide: verdict recorded
  CheckStep --> Decide: verdict recorded
  AgentStep --> Escalated: attempt policy ends without a pass
  WaitPerson --> [*]: need recorded in model, claim released
  Escalated --> [*]: escalation packet
  Passed --> [*]: evidence recorded, review branch left
  Refused --> [*]: reason reported
```

An agent step, for each attempt: create a workspace, build the brief, run the agent under
supervision, read the result file, inspect the diff, create the commit of record. A check step runs
declared checks on that commit. Both end in verdicts.

- Contains no LLM and names no task kind, role or stage.
- Holds no state of its own between decisions: a restart begins at `Decide`.
- `hobsmith run <PI-id>` runs it for one item until it passes, waits for a person, is refused or is
  escalated. A later `hobsmith serve` runs it across the plan, several items at a time.
- When the settings files are changed while it drives, it lets each running item finish its step, reads
  them again and goes on from there. Faulty ones are named and not used.
