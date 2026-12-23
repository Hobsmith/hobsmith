---
type: ADR
id: ADR-SMT-004
name: Task kinds and pipelines are data
status: accepted
---

## Context

Code is one output of the factory. Agents also produce requirements, decisions, architecture,
detailed design, test cases, plans and reviews. Each kind of work needs different write
permissions, different checks and a different human gate. The first milestone handles only one
kind, implementing a coding task, but the others must fit later without a redesign.

## Decision

- **Sysmith's code names no task kind and no process stage.** "Requirements", "design",
  "implement" and the rest are not built in. Every kind, including the one used by the first
  milestone, is defined in the project's configuration. Sysmith may ship example definitions; a
  project can change, remove or add kinds without changing Sysmith.
- A **task kind** definition declares:
  - the paths an agent may edit, and the paths it must not;
  - the input artefacts it is briefed with;
  - the checks that judge the result;
  - the gate policy: which checks must pass, and whether a person must approve.
- A **pipeline** for a task kind is a list of steps. Each step names a role, an agent profile
  (ADR-SMT-006), a context policy (fresh or continued session), what it may write and its gate.
  Roles are names chosen by the project too.
- **The order of work is not coded either.** It comes from the model: a work item names its kind
  and what blocks it. A project that wants requirements before design before code expresses that
  as dependencies between work items, not as a sequence inside Sysmith.
- Every check, whether a program, an LLM reviewer or a person, reports through one verdict
  format: identifier, kind (deterministic, judge, human), verdict and a reference to evidence.
- An LLM reviewer's verdict alone never satisfies a gate.
- A work item whose kind has no definition is refused, with the missing kind named.

## Alternatives considered

- **Hard-code the implement loop now and generalise later.** Rejected: the diff inspector,
  journal and check runner would all assume code, and each would need rework.
- **Build in a fixed set of kinds or a fixed process** (requirements, design, tests, code).
  Rejected by the owner: projects differ in which artefacts they produce and in what order, and a
  fixed process is the main complaint against spec-driven tools.
- **One fixed list of protected files.** Rejected: a coding task must not touch the model or the
  acceptance tests, while a design task may edit only the model.
- **A general workflow language.** Rejected as premature: a list of steps is enough.

## Consequences

- Test author, reviewer, planner and a model escalation ladder become configuration of the same
  loop.
- The first milestone delivers the generic loop plus one example kind definition for a coding
  task. Its tests must include a second, differently shaped kind, to show nothing is hard-coded.
- How task kinds are declared, and where, is part of the open question on PI-SMT-002.
- Spec-driven tools surveyed in 2026 all added a short path for small fixes after users reported
  review fatigue. A lightweight kind for small changes is expected; it is not designed here.
