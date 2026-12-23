---
type: ADR
id: ADR-SMT-002
name: Project state lives in Syscribe; execution state lives in a local SQLite journal
status: accepted
---

## Context

Two kinds of state exist. Project state is what the product is and how far it has come:
requirements, decisions, design, test cases, work items, evidence. Execution state is how Sysmith
got there: which agent tried what, with which model and prompt, at what cost, and what happened.

## Decision

- Syscribe is the system of record for project state, as Markdown files in git.
- Sysmith keeps only execution state, in a local SQLite journal.
- The **attempt** is a first-class journal record, identified by work item, pipeline step, attempt
  number and agent profile. It records agent, agent version, model, prompt version, base commits,
  resulting commits, check verdicts, result, cost, and a pointer to the raw logs.
- Only Sysmith writes work-item status, claims and evidence to the model. Agents do not.
- Nothing needed to continue the project is held only in the journal. Losing the journal loses
  history, not the project.

## Alternatives considered

- **Keep everything in the journal** and export to the model. Rejected: the project would depend
  on a local database that is not reviewed or versioned.
- **Keep execution history in the model too.** Rejected: attempt logs are large, noisy and of no
  interest to a reviewer of the product. The evidence that a work item is done does go in the model.
- **A durable-execution engine** (Temporal, Restate, DBOS). Rejected for the first version: they
  need a server or Postgres. Embedded Rust engines existed in December 2026 but were alpha. A
  hand-written state machine over SQLite is enough for one machine.

## Consequences

- A first-class attempt record leaves room for best-of-N attempts and for a stronger model taking
  over after a failure (ADR-SMT-011), without a schema change.
- Recovery after a crash reads the model for what is claimed and the journal for what was running.
- The journal schema is versioned, and migrations are part of Sysmith.
