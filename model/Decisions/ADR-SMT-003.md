---
type: ADR
id: ADR-SMT-003
name: A deterministic top-level loop; no LLM in the orchestrator
status: accepted
---

## Context

Something has to identify the work, hand it to agents, and decide what passes and what runs next.
That could be a program or an LLM "manager" agent.

## Decision

- The orchestrator is a deterministic program. It contains no LLM. Agents produce work; code
  decides what runs next and what passes.
- **Selecting** ready work is mechanical: Sysmith reads the plan, dependencies, claims and open
  questions from the model (`syscribe next`, `syscribe done`).
- **Determining** the work is the orchestrator's job too (ADR-SMT-012). The owner gives it
  high-level goals. It launches agents to work out the next steps, checks what they propose,
  writes the steps into the model, and drives them to completion, planning again as it goes.
- The judgement in a plan comes from the planning agents. Launching them, checking and recording
  their proposals, and everything after, is code.
- `sysmith run <PI-id>` does this for one goal, one step at a time. `sysmith serve` does it for
  all goals, several steps at a time, and comes later.

## Alternatives considered

- **An LLM manager agent that plans and delegates.** Rejected: its decisions are not repeatable or
  auditable, and it costs tokens on every step. A controlled study (arXiv 2605.09894, May 2026,
  one domain) found deterministic control matched LLM-controlled orchestration on accuracy, with
  lower variance and up to 3.5 times fewer tokens. Stripe's internal coding agents use a coded
  state machine that alternates deterministic and agent steps.
- **Use the issue tracker's statuses as the state machine.** Not applicable: the Syscribe model
  already holds the plan and its states.

## Consequences

- Every transition can be explained from the model, the configuration and the journal.
- The quality of the plan depends on the project's gap rules, on the planning steps and on people
  reviewing what was written.
- The orchestrator's code contains no LLM, but the plan may contain work an LLM proposed. The
  model records which.
